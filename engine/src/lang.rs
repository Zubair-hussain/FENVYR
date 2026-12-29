//! Language detection and one small lexer shared by every feature.
//!
//! The lexer only answers one question: is this byte code, comment or string?
//! That is enough to stop the audit from flagging text inside comments, and to
//! find unbalanced brackets, without needing a full parser per language.

