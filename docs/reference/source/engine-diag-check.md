# check in engine/src/diag.rs

[Documentation](../README.md) · Source reference

Runs every check that applies. `only` limits it to one file and the build it belongs to. The result can still name other files of that build, so a fix that breaks a neighbour is noticed.

## Signature

```
pub fn check(root: &Path, ix: &Index, only: Option<&str>, trusted: bool, progress: &dyn Fn(&str)) -> Report
```

## Source

```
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
// … 49 more lines
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/plugin.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[engine/src/diag.rs, lines 77 to 185](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L77-L185)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
