# scan in engine/src/audit.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn scan(rules: &[Compiled], src: &str, lang: Lang, path: &str) -> (Vec<Finding>, usize)
```

## Source

```
fn scan(rules: &[Compiled], src: &str, lang: Lang, path: &str) -> (Vec<Finding>, usize) {
    let x = lex(src.as_bytes(), lang);
    let code = x.mask(src.as_bytes(), &[Kind::Code]);
    let text = x.mask(src.as_bytes(), &[Kind::Code, Kind::Str]);
    let lines: Vec<&str> = src.split('\n').collect();
    let code_lines: Vec<&str> = code.split('\n').collect();
    let starts: Vec<usize> = std::iter::once(0).chain(src.bytes().enumerate().filter(|(_, b)| *b == b'\n').map(|(i, _)| i + 1)).collect();
    let low = path.to_lowercase();
    let test_file = low.split('/').any(|p| matches!(p, "test" | "tests" | "__tests__" | "testdata" | "fixtures" | "examples")) || low.contains("_test.") || low.contains(".test.") || low.contains(".spec.") || low.rsplit('/').next().is_some_and(|n| n.starts_with("test_"));
    // Rust keeps its tests in the same file, below this marker.
    let tests_from = if lang == Rust { lines.iter().position(|l| l.trim() == "#[cfg(test)]").unwrap_or(usize::MAX) } else { usize::MAX };
    let (mut out, mut suppressed): (Vec<Finding>, usize) = (vec![], 0);
    let tags = if !rules.iter().any(|c| matches!(c.rule.on.as_str(), "tag" | "missing")) { String::new() } else if lang == Lang::Html { markup(src) } else { text.clone() };
    static PAGE: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"(?i)<!doctype html|<html\b").unwrap());
    for c in rules.iter().filter(|c| c.rule.languages.contains(&lang)) {
        if c.rule.on == "missing" {
            // Only whole pages: a part of a page does not need a title of its own.
            let Some(m) = PAGE.find(&tags) else { continue };
            if c.re.is_match(&tags) || c.unless.as_ref().is_some_and(|u| u.is_match(&tags)) { continue; }
            if src.lines().any(|l| l.split_once("sightaud:ignore").is_some_and(|(_, r)| r.contains(&c.rule.id))) { suppressed += 1; continue; }
            let li = starts.partition_point(|&s| s <= m.start()) - 1;
            out.push(Finding { rule: c.rule.id.clone(), severity: c.rule.severity.clone(), cwe: c.rule.cwe, title: c.rule.title.clone(), fix: c.rule.fix.clone(), file: path.into(), line: li as u32 + 1, text: clip(lines[li]), in_test: test_file });
            continue;
        }
        let hay = match c.rule.on.as_str() { "text" => &text, "tag" => &tags, _ => &code };
        for caps in c.re.captures_iter(hay) {
            let m = caps.get(0).unwrap();
            // Skip leading blanks so the line number points at the code.
            let at = m.start() + m.as_str().len() - m.as_str().trim_start().len();
            let li = starts.partition_point(|&s| s <= at) - 1;
            let raw = lines[li];
            if c.unless.as_ref().is_some_and(|u| u.is_match(if c.rule.on == "tag" { m.as_str() } else { raw })) { continue; }
            if c.rule.id == "C006" && caps.get(1).map(|x| x.as_str()) != caps.get(2).map(|x| x.as_str()) { continue; }
            let hushed = |l: &str| l.split_once("sightaud:ignore").is_some_and(|(_, r)| { let r = r.trim(); r.is_empty() || r.contains(&c.rule.id) || !r.chars().any(|c| c.is_ascii_digit()) });
            if hushed(raw) || (li > 0 && code_lines[li - 1].trim().is_empty() && hushed(lines[li - 1])) { suppressed += 1; continue; }
            if out.last().is_some_and(|f: &Finding| f.rule == c.rule.id && f.line == li as u32 + 1) { continue; }
            // Never print a secret back out into a report that gets shared.
            let shown = if c.rule.cwe == 798 { "(hidden: this line holds a secret)".into() } else { clip(raw) };
            out.push(Finding { rule: c.rule.id.clone(), severity: c.rule.severity.clone(), cwe: c.rule.cwe, title: c.rule.title.clone(), fix: c.rule.fix.clone(), file: path.into(), line: li as u32 + 1, text: shown, in_test: test_file || li >= tests_from });
        }
    }
    (out, suppressed)
}
```

[engine/src/audit.rs, lines 76 to 118](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs#L76-L118)

## See also

- [engine/src/audit.rs](../source/engine-audit.md)
