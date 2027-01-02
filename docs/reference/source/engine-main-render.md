# render in engine/src/main.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn render(cmd: &str, r: &Value, p: &Map<String, Value>, streamed: bool) -> String
```

## Source

```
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
// … 43 more lines
```

## Called from

- [engine/src/main.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[engine/src/main.rs, lines 123 to 225](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs#L123-L225)

## See also

- [engine/src/main.rs](../source/engine-main.md)
