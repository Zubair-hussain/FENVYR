//! Language detection and one small lexer shared by every feature.
//!
//! The lexer only answers one question: is this byte code, comment or string?
//! That is enough to stop the audit from flagging text inside comments, and to
//! find unbalanced brackets, without needing a full parser per language.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    C, Cpp, Rust, Go, JavaScript, Jsx, TypeScript, Tsx, Python, Java, CSharp,
    Kotlin, Swift, Php, Ruby, Shell, Sql, Html, Css, Json, Yaml, Toml, Markdown, Text,
}
use Lang::*;

impl Lang {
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

    pub fn is_js(self) -> bool {
        matches!(self, JavaScript | Jsx | TypeScript | Tsx)
    }

    /// A programming language, as opposed to data, markup or prose.
    pub fn is_code(self) -> bool {
        !matches!(self, Html | Css | Json | Yaml | Toml | Markdown | Text)
    }

    /// Languages where every bracket in code must be closed. JSX text, shell
    /// `case x)` and PHP's embedded HTML would all give false alarms.
    pub fn brackets_must_balance(self) -> bool {
        matches!(self, C | Cpp | Rust | Go | JavaScript | TypeScript | Python | Java | CSharp | Kotlin)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Code, Comment, Str }

pub struct Lexed {
    pub kinds: Vec<Kind>,
    /// Byte offset and description of a string or comment that never ends.
    pub unterminated: Option<(usize, &'static str)>,
}

impl Lexed {
    /// Source with everything except the wanted kinds blanked out. Offsets and
    /// line numbers stay identical to the original file.
    pub fn mask(&self, src: &[u8], keep: &[Kind]) -> String {
        let out: Vec<u8> = src.iter().zip(&self.kinds)
            .map(|(&b, k)| if b == b'\n' || (keep.contains(k) && b < 128) { b } else { b' ' })
            .collect();
        // Only ASCII bytes are ever emitted, so this cannot fail.
        String::from_utf8(out).unwrap_or_default()
    }
}

pub fn lex(src: &[u8], lang: Lang) -> Lexed {
    let n = src.len();
    let mut kinds = vec![Kind::Code; n];
    let mut unterminated = None;
    let slash = matches!(lang, C | Cpp | Rust | Go | JavaScript | Jsx | TypeScript | Tsx | Java | CSharp | Kotlin | Swift | Php | Css);
    let hash = matches!(lang, Python | Ruby | Shell | Yaml | Toml | Php | Text);
    let quotes = lang.is_code() || matches!(lang, Json | Yaml | Toml | Css);
    // Open `${` blocks inside template literals: brace depth of each.
    let mut templates: Vec<usize> = Vec::new();
    let mut i = 0;

