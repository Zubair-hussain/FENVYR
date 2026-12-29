//! Offline documentation. Four sources, none of them the internet: the built-in
//! error guide, the compiler's own manual, `go doc`, and any folder the user adds.

use crate::index::{clip, words};
use crate::proc::{app_dir, run, which};
use anyhow::{bail, Result};
use regex::Regex;
use serde::Serialize;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;
use std::time::Duration;

#[derive(Serialize, Clone, Debug)]
pub struct Doc { pub title: String, pub source: String, pub body: String }

struct Entry { keys: Vec<String>, lang: String, title: String, body: String }
static GUIDE: LazyLock<Vec<Entry>> = LazyLock::new(|| include_str!("../../knowledge/errors.md").split("\n## ").skip(1).filter_map(|s| {
    let (head, body) = s.split_once('\n')?;
    let mut p = head.split(" | ");
    Some(Entry { keys: p.next()?.split("; ").map(|k| k.trim().to_lowercase()).collect(), lang: p.next()?.into(), title: p.next()?.into(), body: body.trim().into() })
}).collect());

fn related(a: &str, b: &str) -> bool {
    let family = |l: &str| match l { "c" | "cpp" => 1, "javascript" | "jsx" | "typescript" | "tsx" | "react" => 2, "rust" => 3, "go" => 4, "python" => 5, "java" => 6, _ => 0 };
    a == b || (family(a) != 0 && family(a) == family(b))
}

/// Guide entries whose key appears in the error text, best match first.
pub fn guide(text: &str, lang: Option<&str>) -> Vec<Doc> {
