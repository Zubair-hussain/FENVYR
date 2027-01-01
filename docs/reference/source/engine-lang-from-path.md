# from_path in engine/src/lang.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn from_path(path: &str) -> Option<Lang>
```

## Source

```
    pub fn from_path(path: &str) -> Option<Lang> {
        let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
        if name == "Dockerfile" || name == "Makefile" {
            return Some(Text);
        }
        let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
        Some(match ext.as_str() {
            "c" | "h" => C,
            "cc" | "cpp" | "cxx" | "c++" | "hpp" | "hh" | "hxx" | "ipp" => Cpp,
            "rs" => Rust,
            "go" => Go,
            "js" | "mjs" | "cjs" => JavaScript,
            "jsx" => Jsx,
            "ts" | "mts" | "cts" => TypeScript,
            "tsx" => Tsx,
            "py" | "pyi" => Python,
            "java" => Java,
            "cs" => CSharp,
            "kt" | "kts" => Kotlin,
            "swift" => Swift,
            "php" => Php,
            "rb" => Ruby,
            "sh" | "bash" => Shell,
            "sql" => Sql,
            "html" | "htm" | "vue" | "svelte" => Html,
            "css" | "scss" | "less" => Css,
            "json" => Json,
            "yml" | "yaml" => Yaml,
            "toml" => Toml,
            "md" | "mdx" => Markdown,
            "txt" | "env" | "ini" | "cfg" | "conf" | "properties" => Text,
            _ => return None,
        })
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/lang.rs, lines 18 to 51](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L18-L51)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
