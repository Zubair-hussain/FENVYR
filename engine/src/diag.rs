//! Finding errors: compiler output, syntax parsers and built-in checks, all
//! turned into one `Diagnostic` type.
//!
//! Checks come in two groups. Syntax checks only read files. Build checks
//! (cargo, go, tsc) can run code that belongs to the project, such as a
//! build.rs, so they only run in folders the user has marked as trusted.

use crate::index::{clip, read_text, Index};
use crate::lang::{bracket_error, lex, line_of, Lang};
use crate::proc::{app_dir, run, which};
use anyhow::Result;
use rayon::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use std::time::Duration;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub file: String,
    pub line: u32,
    pub col: u32,
    pub severity: String,
    #[serde(default)] pub code: String,
    pub message: String,
    pub source: String,
    #[serde(default)] pub help: String,
    /// A fix the compiler itself says is safe to apply as is.
    #[serde(default)] pub edits: Vec<Edit>,
    #[serde(default)] pub text: String,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Edit { pub file: String, pub start: usize, pub end: usize, pub text: String }

impl Diagnostic {
    pub fn is_error(&self) -> bool { self.severity == "error" }
    /// Identity that survives lines moving around it.
    pub fn key(&self) -> (String, String, String) { (self.file.clone(), self.code.clone(), self.message.clone()) }
}

#[derive(Serialize, Default, Debug)]
pub struct Report {
    pub diagnostics: Vec<Diagnostic>,
    pub ran: Vec<String>,
    /// Checks that could not run, and why. Never hidden from the user: a clean
    /// result only means something if you know what was checked.
    pub skipped: Vec<String>,
}

// --------------------------------------------------------------------- trust

fn trust_file() -> PathBuf { app_dir().join("trusted.json") }
fn canonical(root: &Path) -> String { std::fs::canonicalize(root).unwrap_or_else(|_| root.into()).to_string_lossy().into_owned() }
pub fn is_trusted(root: &Path) -> bool {
    let list: Vec<String> = std::fs::read(trust_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    list.contains(&canonical(root))
}
pub fn set_trusted(root: &Path, yes: bool) -> Result<()> {
    let mut list: Vec<String> = std::fs::read(trust_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let me = canonical(root);
    list.retain(|p| *p != me);
    if yes { list.push(me); }
    std::fs::create_dir_all(app_dir())?;
    std::fs::write(trust_file(), serde_json::to_vec_pretty(&list)?)?;
    Ok(())
}

// ------------------------------------------------------------------- checking

/// Runs every check that applies. `only` limits it to one file and the build it
/// belongs to. The result can still name other files of that build, so a fix
/// that breaks a neighbour is noticed.
pub fn check(root: &Path, ix: &Index, only: Option<&str>, trusted: bool, progress: &dyn Fn(&str)) -> Report {
    let mut r = Report::default();
    let files: Vec<(&str, Lang)> = ix.files.iter().filter(|f| f.lang.is_code() && only.is_none_or(|o| o == f.path)).map(|f| (f.path.as_str(), f.lang)).collect();
    let of = |ls: &[Lang]| -> Vec<&str> { files.iter().filter(|(_, l)| ls.contains(l)).map(|(p, _)| *p).collect() };
    use Lang::*;

    progress("reading files");
    r.diagnostics.extend(files.par_iter().filter_map(|(p, l)| builtin(root, p, *l)).collect::<Vec<_>>());
    if !files.is_empty() { r.ran.push(format!("built-in syntax checks on {}", count(files.len(), ""))); }

    let data: Vec<&str> = ix.files.iter().filter(|f| f.path.ends_with(".json") && only.is_none_or(|o| o == f.path)).map(|f| f.path.as_str()).collect();
    if !data.is_empty() {
        r.diagnostics.extend(data.par_iter().filter_map(|p| json_error(p, &std::fs::read(root.join(p)).ok()?)).collect::<Vec<_>>());
        r.ran.push(format!("JSON syntax on {}", count(data.len(), "")));
    }

    let js = of(&[JavaScript, TypeScript]);
    if !js.is_empty() { syntax(root, &js, "node", &["--no-warnings", "--experimental-vm-modules", "-e", include_str!("check_js.cjs")], progress, &mut r); }
    let py = of(&[Python]);
    if !py.is_empty() { syntax(root, &py, "python", &["-I", "-S", "-c", include_str!("check_py.py")], progress, &mut r); }

    let c = of(&[C, Cpp]);
    let c: Vec<&str> = c.into_iter().filter(|p| !p.ends_with(".h") && !p.ends_with(".hpp") && !p.ends_with(".hh") && !p.ends_with(".hxx")).collect();
    if !c.is_empty() {
        match ["clang", "gcc"].iter().find_map(|t| which(t).map(|p| (*t, p))) {
            Some((name, exe)) => {
                progress(&format!("checking {} with {name}", count(c.len(), "C and C++ ")));
                let found: Vec<_> = c.par_iter().flat_map_iter(|p| {
                    let mut cmd = Command::new(&exe);
                    cmd.args(["-fsyntax-only", "-Wall", "-Wextra", "-fno-color-diagnostics"].iter().filter(|a| name == "clang" || !a.contains("color")));
                    if root.join("include").is_dir() { cmd.arg("-Iinclude"); }
                    cmd.arg(p);
                    run(&mut cmd, root, None, Duration::from_secs(60)).map(|o| parse_gnu(&o.stderr, name, root, "")).unwrap_or_default()
                }).collect();
                r.diagnostics.extend(found);
                r.ran.push(format!("{name} on {}", count(c.len(), "")));
            }
            None => r.skipped.push("C and C++ compiler checks: neither clang nor gcc is installed, so only built-in checks ran".into()),
        }
    }
    let java = of(&[Java]);
    if !java.is_empty() {
        match which("javac") {
            Some(exe) => {
                progress("checking with javac");
                let out = std::env::temp_dir().join(format!("fenvyr-javac-{}", std::process::id()));
                let _ = std::fs::create_dir_all(&out);
                let mut cmd = Command::new(exe);
                cmd.args(["-proc:none", "-Xlint:all", "-Xmaxerrs", "1000", "-d"]).arg(&out).args(ix.files.iter().filter(|f| f.lang == Java).map(|f| &f.path));
                if let Ok(o) = run(&mut cmd, root, None, Duration::from_secs(180)) { r.diagnostics.extend(parse_gnu(&o.stderr, "javac", root, "")); r.ran.push("javac".into()); }
                let _ = std::fs::remove_dir_all(out);
            }
            None => r.skipped.push("Java compiler checks: javac is not installed".into()),
        }
    }

    // ---- build checks
    let near = |marker: &str, langs: &[Lang]| -> Vec<PathBuf> {
        let mut dirs: Vec<PathBuf> = vec![];
        for p in of(langs) {
            let mut d = Path::new(p).parent();
            let mut found = None;
            while let Some(x) = d { if root.join(x).join(marker).is_file() { found = Some(x.to_path_buf()); if marker != "Cargo.toml" { break; } } d = x.parent(); }
            if let Some(f) = found { if !dirs.contains(&f) { dirs.push(f); } }
        }
        dirs
    };
    for (marker, tool, langs) in [("Cargo.toml", "cargo", &[Rust][..]), ("go.mod", "go", &[Go]), ("tsconfig.json", "node", &[TypeScript, Tsx, JavaScript, Jsx])] {
        for dir in near(marker, langs) {
            let label = if dir.as_os_str().is_empty() { ".".to_string() } else { dir.to_string_lossy().replace('\\', "/") };
            let what = if tool == "node" { "tsc" } else { tool };
            // The top folder needs no name: "cargo", but "cargo in api".
            let place = if label == "." { what.to_string() } else { format!("{what} in {label}") };
            if !trusted { r.skipped.push(format!("{place}: this folder is not trusted yet, and a build can run the project's own code")); continue; }
            let Some(exe) = which(tool) else { r.skipped.push(format!("{place}: {tool} is not installed")); continue };
            progress(&format!("checking with {place}"));
            let full = root.join(&dir);
            let prefix = if label == "." { String::new() } else { format!("{label}/") };
            let res = match tool {
                "cargo" => cargo(&exe, &full, &prefix),
                "go" => go(&exe, &full, root, &prefix),
                _ => {
                    let mut up = Some(full.as_path());
                    let tsc = std::iter::from_fn(|| { let d = up?; up = if d == root { None } else { d.parent() }; Some(d.join("node_modules/typescript/lib/tsc.js")) }).find(|p| p.is_file());
                    let Some(tsc) = tsc else { r.skipped.push(format!("{place}: typescript is not in node_modules, so types were not checked")); continue };
                    tsc_check(&exe, &tsc, &full, root, &prefix)
                }
            };
            match res { Ok(d) => { r.diagnostics.extend(d); r.ran.push(place); } Err(e) => r.skipped.push(format!("{place}: {e:#}")) }
        }
    }

    // A file outside a project is not compiled. Without a word about it, "0 errors" would look like proof.
    for (marker, tool, lang) in [("Cargo.toml", "cargo", Rust), ("go.mod", "go", Go)] {
        let alone: Vec<&str> = of(&[lang]).into_iter().filter(|p| !Path::new(p).ancestors().skip(1).any(|d| root.join(d).join(marker).is_file())).collect();
        if let Some(first) = alone.first() { r.skipped.push(format!("{tool}: {} outside a project ({first}): there is no {marker}, so only built-in checks ran", count(alone.len(), ""))); }
    }

    // ---- one report per problem: compilers explain better than our own checks
    let compiler: HashSet<String> = r.diagnostics.iter().filter(|d| d.source != "fenvyr").map(|d| d.file.clone()).collect();
    r.diagnostics.retain(|d| d.source != "fenvyr" || !compiler.contains(&d.file));
    let mut seen = HashSet::new();
    r.diagnostics.retain(|d| seen.insert((d.file.clone(), d.line, d.col, d.message.clone())));
    r.diagnostics.sort_by(|a, b| (!a.is_error(), &a.file, a.line, a.col).cmp(&(!b.is_error(), &b.file, b.line, b.col)));
    for d in r.diagnostics.iter_mut() {
        if d.text.is_empty() { if let Ok(t) = read_text(&root.join(&d.file)) { d.text = clip(t.lines().nth(d.line.saturating_sub(1) as usize).unwrap_or("")); } }
    }
    r
}

fn diag(file: &str, line: u32, col: u32, severity: &str, message: impl Into<String>, source: &str) -> Diagnostic {
    Diagnostic { file: file.into(), line, col, severity: severity.into(), code: String::new(), message: message.into(), source: source.into(), help: String::new(), edits: vec![], text: String::new() }
}

/// Unclosed strings, comments and brackets. Needs no toolchain at all.
pub fn builtin(root: &Path, path: &str, lang: Lang) -> Option<Diagnostic> {
    let src = std::fs::read(root.join(path)).ok()?;
    let x = lex(&src, lang);
    let conditional = matches!(lang, Lang::C | Lang::Cpp | Lang::CSharp) && src.windows(3).any(|w| w == b"#if");
    let (at, msg) = match x.unterminated {
        Some((at, m)) => (at, m.to_string()),
        None if lang.brackets_must_balance() && !conditional => bracket_error(&src, &x)?,
        None => return None,
    };
    let start = src[..at].iter().rposition(|&b| b == b'\n').map_or(0, |p| p + 1);
    Some(diag(path, line_of(&src, at) as u32, (at - start) as u32 + 1, "error", msg, "fenvyr"))
}

/// Files that may hold comments or a last comma, such as tsconfig.json, are left alone.
fn json_error(path: &str, src: &[u8]) -> Option<Diagnostic> {
    let src = src.strip_prefix(b"\xef\xbb\xbf").unwrap_or(src);
    let name = path.rsplit('/').next().unwrap_or(path);
    let relaxed = ["tsconfig", "jsconfig", ".eslintrc", ".babelrc", "devcontainer"].iter().any(|n| name.starts_with(n)) || path.split('/').any(|d| d == ".vscode");
    if relaxed || src.trim_ascii().is_empty() { return None; }
    let ok = |b: &[u8]| serde_json::from_slice::<serde::de::IgnoredAny>(b);
    ok(src).err()?;
    // Reading it in full takes longer, but explains the mistake better.
    let e = serde_json::from_slice::<Value>(src).err()?;
    // A "/" outside a string means comments, and one value on each line is a common format for logs.
    let (mut inside, mut escaped) = (false, false);
    for &b in src {
        if escaped { escaped = false; } else if inside && b == b'\\' { escaped = true; } else if b == b'"' { inside = !inside; } else if b == b'/' && !inside { return None; }
    }
    let message = e.to_string();
    if message.starts_with("recursion") || src.split(|&b| b == b'\n').filter(|l| !l.trim_ascii().is_empty()).all(|l| ok(l).is_ok()) { return None; }
    let mut d = diag(path, e.line().max(1) as u32, e.column().max(1) as u32, "error", message.split(" at line ").next().unwrap_or(&message), "json");
    d.code = "syntax".into();
    Some(d)
}

fn count(n: usize, kind: &str) -> String { format!("{n} {kind}file{}", if n == 1 { "" } else { "s" }) }

fn syntax(root: &Path, files: &[&str], tool: &str, args: &[&str], progress: &dyn Fn(&str), r: &mut Report) {
    let Some(exe) = which(tool).or_else(|| (tool == "python").then(|| which("python3")).flatten()) else {
        r.skipped.push(format!("{tool} syntax check: {tool} is not installed"));
        return;
    };
    progress(&format!("checking {} with {tool}", count(files.len(), "")));
    let chunk = files.len().div_ceil(rayon::current_num_threads().min(4)).max(50);
    let outs: Vec<_> = files.par_chunks(chunk).map(|c| run(Command::new(&exe).args(args), root, Some(&c.join("\n")), Duration::from_secs(120))).collect();
    for o in outs {
        match o {
            Ok(o) if o.ok => r.diagnostics.extend(o.stdout.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).map(|v| {
                let mut d = diag(v["file"].as_str().unwrap_or(""), v["line"].as_u64().unwrap_or(1) as u32, v["col"].as_u64().unwrap_or(1) as u32, "error", v["message"].as_str().unwrap_or("syntax error"), tool);
                d.code = "syntax".into();
                d
            })),
            Ok(o) => { r.skipped.push(format!("{tool} syntax check failed: {}", if o.timed_out { "took too long" } else { o.stderr.lines().last().unwrap_or("unknown reason") })); return; }
            Err(e) => { r.skipped.push(format!("{tool} syntax check failed: {e:#}")); return; }
        }
    }
    r.ran.push(format!("{tool} syntax check on {}", count(files.len(), "")));
}

fn cargo(exe: &Path, dir: &Path, prefix: &str) -> Result<Vec<Diagnostic>> {
    let mut cmd = Command::new(exe);
    cmd.args(["check", "--workspace", "--all-targets", "--message-format=json", "--quiet"]);
    if let Some(bin) = exe.parent() { prepend_path(&mut cmd, bin); }
    let o = run(&mut cmd, dir, None, Duration::from_secs(600))?;
    if o.timed_out { anyhow::bail!("took longer than 10 minutes"); }
    let v: Vec<_> = o.stdout.lines().filter_map(|l| parse_rustc(l, prefix, dir)).collect();
    // For example a broken Cargo.toml, which has no JSON message.
    if v.is_empty() && !o.ok { anyhow::bail!("{}", o.stderr.lines().find(|l| l.starts_with("error")).unwrap_or("cargo check failed")); }
    Ok(v)
}

fn prepend_path(cmd: &mut Command, dir: &Path) {
    let mut v = vec![dir.to_path_buf()];
    if let Some(p) = std::env::var_os("PATH") { v.extend(std::env::split_paths(&p)); }
    if let Ok(j) = std::env::join_paths(v) { cmd.env("PATH", j); }
}

fn parse_rustc(line: &str, prefix: &str, dir: &Path) -> Option<Diagnostic> {
    let v: Value = serde_json::from_str(line).ok()?;
    let m = &v["message"];
    let level = m["level"].as_str()?;
    if !matches!(level, "error" | "warning") { return None; }
    let span = m["spans"].as_array()?.iter().find(|s| s["is_primary"] == true)?;
    let name = span["file_name"].as_str()?.replace('\\', "/");
    if Path::new(&name).is_absolute() { return None; }
    let mut d = diag(&format!("{prefix}{name}"), span["line_start"].as_u64()? as u32, span["column_start"].as_u64()? as u32, level, m["message"].as_str()?, "cargo");
    d.code = m["code"]["code"].as_str().unwrap_or("").into();
    if let Some(l) = span["label"].as_str() { d.help = l.into(); }
    for c in m["children"].as_array()? {
        let text = c["message"].as_str().unwrap_or("");
        if matches!(c["level"].as_str(), Some("help" | "note")) && !text.starts_with('`') && d.help.len() < 400 {
            if !d.help.is_empty() { d.help.push_str("; "); }
            d.help.push_str(text);
        }
        if !d.edits.is_empty() { continue; }
        for s in c["spans"].as_array().into_iter().flatten() {
            if s["suggestion_applicability"] == "MachineApplicable" {
                let f = s["file_name"].as_str()?.replace('\\', "/");
                if Path::new(&f).is_absolute() || !dir.join(&f).is_file() { d.edits.clear(); break; }
                d.edits.push(Edit { file: format!("{prefix}{f}"), start: s["byte_start"].as_u64()? as usize, end: s["byte_end"].as_u64()? as usize, text: s["suggested_replacement"].as_str()?.into() });
            }
        }
    }
    Some(d)
}

fn go(exe: &Path, dir: &Path, root: &Path, prefix: &str) -> Result<Vec<Diagnostic>> {
    let go = |args: &[&str]| { let mut c = Command::new(exe); c.args(args).env("GOTOOLCHAIN", "local"); run(&mut c, dir, None, Duration::from_secs(300)) };
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let b = go(&["build", "-gcflags=-e", "-o", null, "./..."])?;
    if b.timed_out { anyhow::bail!("took longer than 5 minutes"); }
    let mut v = parse_gnu(&b.stderr, "go", root, prefix);
    if v.is_empty() {
        // vet also type-checks tests, and finds mistakes that still compile.
        let o = go(&["vet", "./..."])?;
        v = parse_gnu(&o.stderr, "go vet", root, prefix);
        let compile = ["undefined:", "cannot use", "declared and not used", "imported and not used", "missing return", "expected "];
        for d in v.iter_mut() { if !compile.iter().any(|c| d.message.contains(c)) { d.severity = "warning".into(); } }
        if v.is_empty() && !b.ok { anyhow::bail!("{}", b.stderr.lines().find(|l| !l.starts_with('#')).unwrap_or("go build failed")); }
    }
    Ok(v)
}

fn tsc_check(node: &Path, tsc: &Path, dir: &Path, root: &Path, prefix: &str) -> Result<Vec<Diagnostic>> {
    let o = run(Command::new(node).arg(tsc).args(["--noEmit", "--pretty", "false"]), dir, None, Duration::from_secs(300))?;
    if o.timed_out { anyhow::bail!("took longer than 5 minutes"); }
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(.+?)\((\d+),(\d+)\): (error|warning) (TS\d+): (.*)$").unwrap());
    Ok(o.stdout.lines().filter_map(|l| {
        let c = RE.captures(l)?;
        let mut d = diag(&relative(&c[1], root, prefix)?, c[2].parse().ok()?, c[3].parse().ok()?, &c[4], &c[6], "tsc");
        d.code = c[5].into();
        Some(d)
    }).collect())
}

/// `file:line:col: error: message`, used by gcc, clang, go and javac.
fn parse_gnu(text: &str, source: &str, root: &Path, prefix: &str) -> Vec<Diagnostic> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:vet: )?((?:[A-Za-z]:)?[^:\n]+):(\d+):(?:(\d+):)? (?:(fatal error|error|warning|note): )?(.*)$").unwrap());
    let mut out: Vec<Diagnostic> = vec![];
    for l in text.lines() {
        let Some(c) = RE.captures(l.trim_end()) else { continue };
        let Some(file) = relative(&c[1], root, prefix) else { continue };
        let sev = c.get(4).map_or("error", |m| m.as_str());
        if sev == "note" { if let Some(d) = out.last_mut() { d.help = c[5].into(); } continue; }
        let mut msg = c[5].to_string();
        let mut code = String::new();
        if let Some(i) = msg.rfind(" [-W") { code = msg[i + 2..].trim_end_matches(']').into(); msg.truncate(i); }
        let mut d = diag(&file, c[2].parse().unwrap_or(1), c.get(3).and_then(|m| m.as_str().parse().ok()).unwrap_or(1), if sev == "warning" { sev } else { "error" }, msg, source);
        d.code = code;
        out.push(d);
    }
    out
}

/// Project-relative path, or None for files outside the project.
fn relative(p: &str, root: &Path, prefix: &str) -> Option<String> {
    let p = p.trim().replace('\\', "/");
    if Path::new(&p).is_absolute() || p.starts_with('/') {
        let strip = |s: String| s.trim_start_matches("//?/").to_string();
        let r = strip(root.to_string_lossy().replace('\\', "/"));
        let (pl, rl) = if cfg!(windows) { (p.to_lowercase(), r.to_lowercase()) } else { (p.clone(), r.clone()) };
        return pl.strip_prefix(&rl).filter(|x| x.starts_with('/')).map(|x| p[p.len() - x.len() + 1..].to_string());
    }
    let mut parts: Vec<&str> = prefix.split('/').filter(|s| !s.is_empty()).collect();
    for s in p.split('/') { match s { "." | "" => {} ".." => { parts.pop()?; } s => parts.push(s) } }
    Some(parts.join("/"))
}

// -------------------------------------------------------------- pasted errors

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Frame { pub file: String, pub line: u32, pub in_project: bool, pub text: String }

/// Pulls every file:line out of a pasted error, panic or stack trace and
/// matches it to a file in the project.
pub fn trace(root: &Path, ix: &Index, text: &str) -> Vec<Frame> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r#"File "([^"]+)", line (\d+)|((?:[A-Za-z]:)?[\w@%+~ ./\\-]*[\w-]+\.(?:rs|go|tsx?|jsx?|mjs|cjs|mts|py|cpp|cc|cxx|c|hpp|h|java|cs|kt|swift|php|rb))(?::(\d+)|\((\d+)|:line (\d+)| on line (\d+))"#).unwrap());
    let mut out: Vec<Frame> = vec![];
    for c in RE.captures_iter(text) {
        let raw = c.get(1).or(c.get(3)).map_or("", |m| m.as_str()).trim().replace('\\', "/");
        let raw = raw.rsplit("at ").next().unwrap_or(&raw).trim_start_matches("./");
        let Some(line) = [2, 4, 5, 6, 7].iter().find_map(|&i| c.get(i)).and_then(|m| m.as_str().parse().ok()) else { continue };
        // Longest matching path ending wins, so src/a.rs beats other/a.rs.
        let best = ix.files.iter().filter(|f| raw == f.path || raw.ends_with(&format!("/{}", f.path)) || f.path.ends_with(&format!("/{raw}")))
            .max_by_key(|f| (raw == f.path, f.path.len()));
        let (file, in_project) = best.map_or((raw.to_string(), false), |f| (f.path.clone(), true));
        let text = if in_project { read_text(&root.join(&file)).ok().and_then(|t| t.lines().nth((line as usize).saturating_sub(1)).map(clip)).unwrap_or_default() } else { String::new() };
        let f = Frame { file, line, in_project, text };
        if !out.contains(&f) { out.push(f); }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parses_compiler_formats() {
        let r = Path::new("C:/p");
        let g = parse_gnu("# demo\n.\\main.go:5:2: undefined: x\nvet: ./a.go:3:1: expected ')'\n", "go", r, "svc/");
        assert_eq!((g[0].file.as_str(), g[0].line, g[0].col, g[0].message.as_str()), ("svc/main.go", 5, 2, "undefined: x"));
        assert_eq!(g[1].file, "svc/a.go");
        let c = parse_gnu("a.c:4:9: warning: unused variable 'q' [-Wunused-variable]\na.c:4:9: note: here\na.c:9:1: error: expected ';'\n/usr/include/stdio.h:1:1: error: no\n", "gcc", r, "");
        assert_eq!((c.len(), c[0].code.as_str(), c[0].severity.as_str(), c[0].help.as_str()), (2, "-Wunused-variable", "warning", "here"));
        assert_eq!(parse_gnu("A.java:7: error: ';' expected\n", "javac", r, "")[0].line, 7);
    }
    #[test] fn parses_rustc_json() {
        let l = r#"{"message":{"level":"error","message":"mismatched types","code":{"code":"E0308"},"spans":[{"is_primary":true,"file_name":"src\\main.rs","line_start":2,"column_start":5,"label":"expected u32"}],"children":[{"level":"help","message":"try this","spans":[]}]}}"#;
        let d = parse_rustc(l, "", Path::new(".")).unwrap();
        assert_eq!((d.file.as_str(), d.code.as_str(), d.help.as_str()), ("src/main.rs", "E0308", "expected u32; try this"));
    }
    #[test] fn stack_traces_map_to_project_files() {
        let t = tempfile::tempdir().unwrap();
        for f in ["src/app.rs", "other/app.rs", "web/a.js", "x.py"] { let p = t.path().join(f); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, "one\ntwo\nthree\n").unwrap(); }
        let ix = Index::refresh(t.path(), None, &|_, _| {}).unwrap().0;
        let f = trace(t.path(), &ix, "thread 'main' panicked at src\\app.rs:2:5:\n  File \"/home/me/x.py\", line 3, in f\n    at run (C:\\w\\web\\a.js:1:9)\n    at node:internal/x.js:4:1\n");
        assert_eq!((f[0].file.as_str(), f[0].line, f[0].text.as_str()), ("src/app.rs", 2, "two"));
        assert_eq!((f[1].file.as_str(), f[1].line), ("x.py", 3));
        assert_eq!((f[2].file.as_str(), f[2].line), ("web/a.js", 1));
        assert!(!f[3].in_project);
    }
    #[test] fn broken_json_is_found_and_relaxed_files_are_not() {
        let d = json_error("package.json", b"{\n  \"a\": 1,\n}\n").unwrap();
        assert_eq!((d.line, d.message.as_str()), (3, "trailing comma"));
        for (p, s) in [("a.json", "{\"u\": \"http://x\"}"), ("a.json", "\u{feff}{}"), ("a.json", ""), ("a.json", "// note\n{}"), ("log.json", "{\"a\":1}\n{\"a\":2}\n"), ("tsconfig.json", "{\"a\": 1,}"), (".vscode/settings.json", "{\"a\": 1,}")] { assert!(json_error(p, s.as_bytes()).is_none(), "{p} {s}"); }
    }
    #[test] fn files_outside_a_project_are_named() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("main.go"), "package main\nfunc main() { x := 1 }\n").unwrap();
        let ix = Index::refresh(t.path(), None, &|_, _| {}).unwrap().0;
        assert!(check(t.path(), &ix, None, true, &|_| {}).skipped.iter().any(|s| s.contains("no go.mod")));
        std::fs::write(t.path().join("go.mod"), "module x\n").unwrap();
        assert!(!check(t.path(), &ix, None, false, &|_| {}).skipped.iter().any(|s| s.contains("no go.mod")));
    }
    #[test] fn untrusted_projects_never_run_a_build() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("Cargo.toml"), "[package]\nname=\"x\"\n").unwrap();
        std::fs::write(t.path().join("main.rs"), "fn main() {").unwrap();
        let ix = Index::refresh(t.path(), None, &|_, _| {}).unwrap().0;
        let r = check(t.path(), &ix, None, false, &|_| {});
        assert!(r.skipped.iter().any(|s| s.contains("not trusted")));
        assert!(!r.ran.iter().any(|s| s.contains("cargo")));
        assert_eq!(r.diagnostics.len(), 1, "the built-in check still finds the open brace");
    }
}
