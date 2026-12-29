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

