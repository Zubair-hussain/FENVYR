# request in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

What curl reads from its input. Arguments would be visible to other programs.

## Signature

```
fn request(&self, path: &str, body: Option<&str>, seconds: u32) -> String
```

## Source

```
    fn request(&self, path: &str, body: Option<&str>, seconds: u32) -> String {
        let quote = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t"));
        let proto = if self.address.starts_with("https") { "=https" } else { "=http" };
        let mut c = format!("url = {}\nproto = \"{proto}\"\nsilent\nno-buffer\nconnect-timeout = 15\nmax-time = {seconds}\nheader = {}\nwrite-out = \"\\n%{{http_code}} %{{time_appconnect}}\"\n", quote(&format!("{}{path}", self.address)), quote(&format!("Authorization: Bearer {}", self.key)));
        if let Some(b) = body { c += &format!("header = \"Content-Type: application/json\"\nheader = \"Expect:\"\ndata-raw = {}\n", quote(b)); }
        c
    }
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [ui/internal/webapp/webapp_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go)

[engine/src/cloud.rs, lines 128 to 134](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L128-L134)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
