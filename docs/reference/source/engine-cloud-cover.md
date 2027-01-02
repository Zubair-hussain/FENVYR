# cover in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn cover(&mut self, text: &str) -> String
```

## Source

```
    fn cover(&mut self, text: &str) -> String {
        // In each rule, the group is the secret itself.
        static RULES: LazyLock<Vec<Regex>> = LazyLock::new(|| [
            r"-----BEGIN [A-Z ]*PRIVATE KEY-----([\s\S]+?)-----END",
            r"\b((?:AKIA|ASIA)[A-Z0-9]{16}|gh[pousr]_[A-Za-z0-9]{30,}|github_pat_\w{30,}|glpat-[\w-]{20,}|xox[abprs]-[\w-]{10,}|AIza[\w-]{35}|(?:sk|pk|rk)[-_][\w-]{20,}|npm_[A-Za-z0-9]{30,}|hf_[A-Za-z0-9]{30,}|fv_[\w-]{43}|eyJ[\w-]{10,}\.[\w-]{10,}\.[\w-]{5,})",
            r#"(?i)(?:password|passwd|passphrase|pwd|secret|token|api_?-?key|access_?-?key|private_?-?key|credentials?)\w*["'`]?\s*(?::=|=>|[:=])\s*["'`]([^"'`\s]{6,})["'`]"#,
            r"(?im)^\s*(?:export\s+)?[A-Z0-9_]*(?:PASSWORD|PASSWD|SECRET|TOKEN|API_?KEY|ACCESS_?KEY|PRIVATE_?KEY)[A-Z0-9_]*=([^\s\x22'`(){};]{6,})\s*$",
            r"(?i)\b[a-z][a-z0-9+.-]*://[^\s:/@]+:([^\s:/@]{3,})@",
        ].iter().map(|r| Regex::new(r).unwrap()).collect());
        let mut text = text.to_string();
        for r in RULES.iter() {
            let mut out = String::with_capacity(text.len());
            let mut at = 0;
            for m in r.captures_iter(&text).filter_map(|c| c.get(1)) {
                if m.as_str().contains(STANDS_FOR) { continue; }
                let n = self.0.iter().position(|s| s == m.as_str()).unwrap_or_else(|| { self.0.push(m.as_str().into()); self.0.len() - 1 });
                out += &text[at..m.start()];
                out += &format!("{STANDS_FOR}_{n}_");
                at = m.end();
            }
            out += &text[at..];
            text = out;
        }
        text
    }
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)

[engine/src/cloud.rs, lines 240 to 264](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L240-L264)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
