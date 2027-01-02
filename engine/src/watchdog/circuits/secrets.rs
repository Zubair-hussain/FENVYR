//! Privacy: passwords and keys in your environment are hidden from the programs
//! Fenvyr starts. A compiler, a plugin or a model has no use for them.
//!
//! A command of your own, such as `/fix run npm test`, still gets everything.

use std::process::Command;

pub const NAME: &str = "secrets";

/// `GITHUB_TOKEN`, `AWS_SECRET_ACCESS_KEY` and `DB_PASSWORD`, but not `TOKENIZERS_PARALLELISM`.
pub fn looks_secret(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    let words: Vec<&str> = name.split(['_', '-', '.']).collect();
    words.iter().any(|w| matches!(*w, "TOKEN" | "TOKENS" | "SECRET" | "SECRETS" | "PASSWORD" | "PASSWD" | "PASSPHRASE" | "APIKEY" | "CREDENTIAL" | "CREDENTIALS" | "PAT"))
        || words.len() > 1 && words.last() == Some(&"KEY")
        || matches!(name.as_str(), "DATABASE_URL" | "REDIS_URL" | "MONGODB_URI") || name.ends_with("CONNECTION_STRING")
}

/// Takes them out of `cmd` and says how many. What Fenvyr set itself stays.
pub fn hide(cmd: &mut Command, names: impl Iterator<Item = String>, keep: &[String]) -> usize {
    let set: Vec<String> = cmd.get_envs().map(|(k, _)| k.to_string_lossy().into_owned()).collect();
    names.filter(|n| looks_secret(n) && !keep.iter().chain(&set).any(|k| k.eq_ignore_ascii_case(n))).map(|n| { cmd.env_remove(n); }).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn secrets_are_told_from_settings() {
        for s in ["GITHUB_TOKEN", "AWS_SECRET_ACCESS_KEY", "OPENAI_API_KEY", "db_password", "GH_PAT", "DATABASE_URL", "GOOGLE_APPLICATION_CREDENTIALS"] { assert!(looks_secret(s), "{s}"); }
        for s in ["PATH", "HOME", "TOKENIZERS_PARALLELISM", "KEYBOARD_LAYOUT", "CARGO_HOME", "PATTERN", "GOPATH", "KEY"] { assert!(!looks_secret(s), "{s}"); }
    }
    #[test] fn only_foreign_secrets_are_hidden() {
        let mut c = Command::new("x");
        c.env("LLAMA_API_KEY", "ours");
        let names = ["PATH", "LLAMA_API_KEY", "GITHUB_TOKEN", "MY_TOKEN"].map(String::from);
        assert_eq!(hide(&mut c, names.into_iter(), &["my_token".into()]), 1);
        let left: Vec<_> = c.get_envs().map(|(k, v)| (k.to_str().unwrap(), v.is_some())).collect();
        assert_eq!(left, [("GITHUB_TOKEN", false), ("LLAMA_API_KEY", true)]);
    }
}
