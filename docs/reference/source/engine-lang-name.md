# name in engine/src/lang.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn name(self) -> &'static str
```

## Source

```
    pub fn name(self) -> &'static str {
        match self {
            C => "c", Cpp => "cpp", Rust => "rust", Go => "go", JavaScript => "javascript",
            Jsx => "jsx", TypeScript => "typescript", Tsx => "tsx", Python => "python",
            Java => "java", CSharp => "csharp", Kotlin => "kotlin", Swift => "swift",
            Php => "php", Ruby => "ruby", Shell => "shell", Sql => "sql", Html => "html",
            Css => "css", Json => "json", Yaml => "yaml", Toml => "toml",
            Markdown => "markdown", Text => "text",
        }
    }
```

[engine/src/lang.rs, lines 53 to 62](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/lang.rs#L53-L62)

## See also

- [engine/src/lang.rs](../source/engine-lang.md)
