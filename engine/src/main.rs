mod audit;
mod cloud;
mod create;
mod diag;
mod docs;
mod fix;
mod index;
mod lang;
mod model;
mod plugin;
mod proc;
mod serve;
mod skill;
mod watchdog;

use serde_json::{json, Map, Value};
use std::io::{Read, Write};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};

const HELP: &str = "fenvyr-engine: a local assistant for code, pictures and video. Nothing you give it leaves\nthis computer, unless you connect the cloud models and one of them answers.

Usage: fenvyr-engine [--root DIR] [--json] COMMAND

  index                       read the project (only changed files after the first time)
  search WORDS                ranked search: \"where is the login token checked\"
  find TEXT [--regex]         exact text search
  symbol NAME                 where a function or type is defined
  errors [FILE]               find errors with every checker that applies
  fix FILE:LINE | --all       fix errors; each change is checked and can be undone
  fix --run \"CMD\"             fix code until a command (such as your tests) passes
  undo                        take back the newest fix
  explain FILE:LINE | TEXT    explain a line of code or a pasted error (- reads stdin)
  ask QUESTION                ask about the project
  chat TEXT                   talk about anything
  talk TEXT                   the same, but it chooses between chat, code, picture and video
  image TEXT                  draw a picture (--four-k, --shape wide|tall|square, --seed N)
  edit [PICTURE] TEXT         change a picture; without a name, the newest one
  video TEXT                  a short film from drawn pictures (--seconds N, --music FILE)
  video TEXT --pictures A,B   the same, from pictures you have
  plugins                     list plugins; plugin add FOLDER | remove | on | off NAME
  skills [WORDS]              skills written for Claude Code and Codex: list or search them
  SKILL TEXT                  call one, such as: frontend-design \"a page for a bakery\"
  sightaud [PATH]             security and quality audit (a plugin)
  seo [PATH], access [PATH]   check web pages for search engines, and for people (plugins)
  docs QUERY | docs --add DIR offline documentation
  trust | untrust             allow builds here, which can run the project's code
  models                      list installed models
  cloud                       stronger models with a paid key: how much is used, and until when
  cloud connect ADDRESS       asks for the key; cloud off removes it
  watchdog                    how busy and hot this computer is, and the limits for Fenvyr
  watchdog cpu N              use at most N percent; also gpu N, heat N (°C) and reset
  serve                       JSON lines on stdin and stdout, for user interfaces

Options: --limit N  --model NAME  --methods compiler,patch,context,loop
         --at FILE:LINE  --tests (audit test code too)  --format text|md|sarif
         --fail-on critical|high|medium|low  --no-model";

// `print!` stops the whole program when the reader is gone, as in `fenvyr find x | head -1`.
// That could happen in the middle of a repair, so a closed output is ignored.
macro_rules! out { ($end:literal, $($a:tt)*) => {{ let mut o = std::io::stdout(); let _ = write!(o, "{}{}", format_args!($($a)*), $end).and_then(|_| o.flush()); }}; }
macro_rules! note { ($($a:tt)*) => {{ let _ = writeln!(std::io::stderr(), $($a)*); }}; }

fn many(n: &Value, word: &str) -> String { format!("{n} {word}{}", if n == 1 { "" } else { "s" }) }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(match run(args) { Ok(c) => c, Err(e) => { note!("error: {e:#}"); 2 } });
}

fn run(args: Vec<String>) -> anyhow::Result<i32> {
    let (mut root, mut as_json, mut words, mut p) = (".".to_string(), false, Vec::<String>::new(), Map::new());
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().ok_or_else(|| anyhow::anyhow!("{name} needs a value"));
        match a.as_str() {
            "--root" => root = val("--root")?,
            "--json" => as_json = true,
            "--limit" => { p.insert("limit".into(), val("--limit")?.parse::<u64>().map_err(|_| anyhow::anyhow!("--limit needs a number"))?.into()); }
            "--seconds" | "--seed" => { p.insert(a[2..].into(), val(&a)?.parse::<i64>().map_err(|_| anyhow::anyhow!("{a} needs a number"))?.into()); }
            "--shape" | "--music" | "--pictures" | "--model" | "--methods" | "--run" | "--at" | "--format" | "--fail-on" | "--add" => { let v = val(&a)?; p.insert(a[2..].replace('-', "_"), v.into()); }
            "--four-k" | "--no-captions" | "--regex" | "--all" | "--tests" | "--no-model" => { p.insert(a[2..].replace('-', "_"), true.into()); }
            "-h" | "--help" | "help" => { out!("\n", "{HELP}"); return Ok(0); }
            "--version" => { out!("\n", "fenvyr-engine {}", env!("CARGO_PKG_VERSION")); return Ok(0); }
            s if s.starts_with("--") => anyhow::bail!("unknown option {s}. Run with --help to see them all"),
            _ => words.push(a),
        }
    }
    if words.is_empty() { out!("\n", "{HELP}"); return Ok(0); }
    let cmd = words.remove(0);
    let mut text = words.join(" ");
    if text == "-" { text.clear(); std::io::stdin().read_to_string(&mut text)?; }
    // Typed in, the key does not end up in the history of the terminal.
    if cmd == "cloud" && text.starts_with("connect ") && text.split_whitespace().count() == 2 {
        note!("Key:");
        let mut key = String::new();
        std::io::stdin().read_line(&mut key)?;
        text = format!("{text} {}", key.trim());
    }
    p.insert("text".into(), text.into());
    watchdog::start();
    let mut engine = serve::Engine::new(&root, Arc::new(AtomicBool::new(false)))?;
    if cmd == "serve" { return serve::serve(engine).map(|_| 0); }

    let quiet = as_json;
    let (streamed, told) = (AtomicBool::new(false), AtomicBool::new(false));
    let r = engine.call(&cmd, &Value::Object(p.clone()), &|event, v| match event {
        "progress" if !quiet => note!("  {}", v.as_str().unwrap_or("")),
        "facts" if !quiet => { out!("", "{}", render("facts", &v, &p, false)); told.store(true, Ordering::Relaxed); }
        "token" if !quiet && !streamed.load(Ordering::Relaxed) && told.load(Ordering::Relaxed) => { out!("", "The model's view (it can be wrong):\n{}", v.as_str().unwrap_or("")); streamed.store(true, Ordering::Relaxed); }
        "token" if !quiet => { out!("", "{}", v.as_str().unwrap_or("")); streamed.store(true, Ordering::Relaxed); }
        _ => {}
    })?;
    if as_json { out!("\n", "{}", serde_json::to_string_pretty(&r)?); } else { out!("", "{}", render(r["as"].as_str().unwrap_or(&cmd), &r, &p, streamed.load(Ordering::Relaxed))); }

    Ok(match cmd.as_str() {
        "errors" => r["diagnostics"].as_array().is_some_and(|a| a.iter().any(|d| d["severity"] == "error")) as i32,
        "fix" => (r["fixed"] != r["total"]) as i32,
        _ if r["as"] == "sightaud" => p.get("fail_on").and_then(|s| s.as_str()).is_some_and(|s| r["findings"].as_array().is_some_and(|a| a.iter().any(|f| audit::rank(f["severity"].as_str().unwrap_or("")) <= audit::rank(s)))) as i32,
        _ => 0,
    })
}

fn render(cmd: &str, r: &Value, p: &Map<String, Value>, streamed: bool) -> String {
    let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut o = String::new();
    match cmd {
        "index" => {
            o += &format!("{}, {}, {} ({} updated, {} removed, {} too large) in {:.2}s\n", many(&r["files"], "file"), many(&r["lines"], "line"), many(&r["symbols"], "symbol"), r["updated"], r["removed"], r["skipped"], r["seconds"].as_f64().unwrap_or(0.0));
            for l in list(&r["languages"]).iter().take(12) { o += &format!("  {:<12} {} lines\n", s(&l[0]), l[1]); }
        }
        "search" | "find" => {
            for h in list(&r["hits"]) { o += &format!("{}:{}: {}\n", s(&h["file"]), h["line"], s(&h["text"])); }
            if o.is_empty() { o += "Nothing found.\n"; }
        }
        "symbol" => {
            for h in list(&r["symbols"]) { o += &format!("{}:{}: {} {}\n", s(&h["file"]), h["line"], s(&h["kind"]), s(&h["name"])); }
            if o.is_empty() { o += "Nothing found.\n"; }
        }
        "errors" => {
            let d = list(&r["diagnostics"]);
            for d in &d {
                o += &format!("{}:{}:{}: {}: {}{}\n", s(&d["file"]), d["line"], d["col"], s(&d["severity"]), s(&d["message"]), if s(&d["code"]).is_empty() { String::new() } else { format!(" [{}]", s(&d["code"])) });
                if !s(&d["text"]).is_empty() { o += &format!("    {}\n", s(&d["text"])); }
                if !s(&d["help"]).is_empty() { o += &format!("    help: {}\n", s(&d["help"])); }
            }
            let e = d.iter().filter(|d| d["severity"] == "error").count();
            o += &format!("\n{}, {}\n", many(&json!(e), "error"), many(&json!(d.len() - e), "warning"));
            for x in list(&r["ran"]) { o += &format!("  checked: {}\n", s(&x)); }
            for x in list(&r["skipped"]) { o += &format!("  NOT checked: {}\n", s(&x)); }
        }
        "fix" => {
            for x in list(&r["results"]) {
                let t = &x["target"];
                o += &format!("{} {}:{}: {}\n", if x["fixed"] == true { "FIXED" } else { "NOT FIXED" }, s(&t["file"]), t["line"], s(&t["message"]).lines().next().unwrap_or(""));
                for a in list(&x["attempts"]) { o += &format!("  {:<9} {} {:.1}s {}\n", s(&a["method"]), if a["ok"] == true { "worked" } else { "failed" }, a["seconds"].as_f64().unwrap_or(0.0), s(&a["reason"]).lines().next().unwrap_or("")); }
                if x["fixed"] == true { o += &format!("  proved by: {}\n{}", s(&x["verified_by"]), s(&x["diff"])); }
                if !s(&x["note"]).is_empty() { o += &format!("  {}\n", s(&x["note"])); }
            }
            o += &format!("{} of {} fixed\n", r["fixed"], r["total"]);
        }
        "undo" => o += &format!("Restored {}\n", list(&r["restored"]).iter().map(s).collect::<Vec<_>>().join(", ")),
        "facts" => {
            for f in list(&r["frames"]) { o += &format!("{}:{}  {}\n", s(&f["file"]), f["line"], s(&f["text"])); }
            for d in list(&r["docs"]) { o += &format!("\n{} ({})\n{}\n", s(&d["title"]), s(&d["source"]), s(&d["body"]).lines().take(14).collect::<Vec<_>>().join("\n")); }
            if !o.is_empty() { o += "\n"; }
        }
        "image" => o += &format!("{}\n{} x {} pixels, drawn in {:.0} seconds, seed {}\n", s(&r["file"]), r["width"], r["height"], r["seconds"].as_f64().unwrap_or(0.0), r["seed"]),
        "video" => {
            for x in list(&r["shots"]) { if !s(&x["caption"]).is_empty() { o += &format!("  {}\n", s(&x["caption"])); } }
            o += &format!("{}\n{:.0} seconds long, made in {:.0} seconds\n", s(&r["file"]), r["length"].as_f64().unwrap_or(0.0), r["seconds"].as_f64().unwrap_or(0.0));
        }
        "plugins" | "plugin" => {
            if !r["added_plugin"].is_null() { o += &format!("Added {}. Use it with: fenvyr {}\n", s(&r["added_plugin"]["name"]), s(&r["added_plugin"]["command"])); }
            if !r["removed_plugin"].is_null() { o += &format!("Removed {}\n", s(&r["removed_plugin"])); }
            for g in list(&r["plugins"]) { o += &format!("{:<4} {:<12} {}{}\n", if g["on"] == true { "on" } else { "off" }, s(&g["command"]), s(&g["about"]), if g["bundled"] == true { "  (comes with Fenvyr)" } else { "" }); }
        }
        "skills" => {
            for g in list(&r["repos"]) { o += &format!("{:<26} {:>3} skills  {}\n", s(&g["short"]), g["count"], s(&g["about"])); }
            for k in list(&r["skills"]) { o += &format!("{:<34} {}\n", s(&k["call"]), s(&k["about"])); }
            o += &if !r["repos"].is_null() { format!("\n{} skills. See those of one with: fenvyr skills NAME, or search: fenvyr skills landing page\n", r["count"]) }
                else if o.is_empty() { "No skill fits these words.\n".into() } else { "\nCall one with: fenvyr NAME \"what you want\"\n".to_string() };
        }
        "explain" | "ask" | "chat" => {
            if !streamed { o += &s(&r["answer"]); }
            let src = list(&r["sources"]);
            if !src.is_empty() { o += &format!("\n\nRead: {}\n", src.iter().map(s).collect::<Vec<_>>().join(", ")); }
            o += "\n";
        }
        "sightaud" => match p.get("format").and_then(|f| f.as_str()) {
            Some("md") => o += &s(&r["markdown"]),
            Some("sarif") => o += &format!("{}\n", serde_json::to_string_pretty(&r["sarif"]).unwrap_or_default()),
            _ => {
                for f in list(&r["findings"]) { o += &format!("{:<8} {} {}:{}\n         {}\n         {}\n         fix: {}\n", s(&f["severity"]).to_uppercase(), s(&f["rule"]), s(&f["file"]), f["line"], s(&f["title"]), s(&f["text"]), s(&f["fix"])); }
                let c = &r["counts"];
                o += &format!("\n{} critical, {} high, {} medium, {} low in {} ({}, {} rules, {} ignored by comment)\n", c["critical"], c["high"], c["medium"], c["low"], many(&r["files"], "file"), many(&r["lines"], "line"), r["rules"], r["suppressed"]);
            }
        },
        "docs" => {
            if let Some(n) = r["added"].as_u64() { o += &format!("{n} documents added\n"); }
            for d in list(&r["docs"]) { o += &format!("{} ({})\n{}\n\n", s(&d["title"]), s(&d["source"]), s(&d["body"])); }
            if o.is_empty() { o += "Nothing found in the offline documentation.\n"; }
        }
        "models" => {
            for m in list(&r["models"]) { o += &format!("{}  {} MB\n", s(&m["name"]), m["bytes"].as_u64().unwrap_or(0) / 1_000_000); }
            for m in list(&r["cloud"]) { o += &format!("{}  in the cloud\n", s(&m["name"])); }
            if o.is_empty() { o += "No models installed. Put a .gguf file in ~/.fenvyr/models\n"; }
        }
        "cloud" => {
            if r["connected"] != true { o += "The cloud models are not connected, and nothing is sent to them. With a key: fenvyr cloud connect ADDRESS\n"; }
            else {
                o += &if r["problem"].is_null() { format!("Connected until {}, {}% of this month used\n", s(&r["until"]).chars().take(10).collect::<String>(), r["used"]) } else { format!("Connected, but {}\n", s(&r["problem"])) };
                for m in list(&r["models"]) { o += &format!("  {:<15} {}\n", s(&m["name"]), s(&m["about"])); }
                o += "Use one with --model NAME. Questions for it, and the code they need, leave this computer.\n";
            }
        }
        "watchdog" => {
            for c in list(&r["circuits"]) { o += &format!("{:<13} {:<12} {}\n", s(&c["name"]), s(&c["state"]).replace('_', " "), s(&c["says"])); }
            let l = &r["limits"];
            o += &format!("\nLimits: processor {}%, graphics card {}%, heat {} °C. Change one with: fenvyr watchdog cpu 60\nLog: {}\n", l["cpu"], l["gpu"], l["heat"], s(&r["log"]));
        }
        _ => o += &format!("{}\n", serde_json::to_string_pretty(&json!(r)).unwrap_or_default()),
    }
    o
}
