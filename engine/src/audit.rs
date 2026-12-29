//! The rule engine behind /sightaud and every other audit plugin. It needs no
//! model and no network. The rules themselves are data: plugins/sightaud/rules.json.
//!
//! A rule is a pattern, matched against code with comments (and usually string
//! contents) blanked out. Each rule carries an example it must catch and one it
//! must leave alone; the tests run both. These are pattern checks, not proof:
//! they show where to look, and a clean audit does not mean a project is safe.

use anyhow::{bail, Context, Result};
use crate::index::{clip, read_text, Index};
use crate::lang::{lex, Kind, Lang};
use rayon::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;

/// One rule, as written in a plugin's rules.json.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub languages: Vec<Lang>,
    pub severity: String,
    #[serde(default)] pub cwe: u32,
    pub title: String,
    pub fix: String,
    /// "code", or "text" to look inside strings too: for SQL, keys and URLs.
    #[serde(rename = "match")] pub on: String,
    pub pattern: String,
    /// Skip the match when its line also matches this.
    #[serde(default)] pub unless: String,
    #[serde(default)] #[cfg_attr(not(test), allow(dead_code))] pub bad: String,
    #[serde(default)] #[cfg_attr(not(test), allow(dead_code))] pub good: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct Finding { pub rule: String, pub severity: String, pub cwe: u32, pub title: String, pub fix: String, pub file: String, pub line: u32, pub text: String, pub in_test: bool }

#[derive(Serialize, Debug)]
pub struct Audit { pub findings: Vec<Finding>, pub counts: BTreeMap<String, usize>, pub files: usize, pub lines: u64, pub rules: usize, pub suppressed: usize }

use Lang::Rust;

pub struct Compiled { rule: Rule, re: Regex, unless: Option<Regex> }

pub fn parse(json: &str) -> Result<Vec<Rule>> { serde_json::from_str(json).context("the rules file is not valid") }

pub fn compile(rules: &[Rule]) -> Result<Vec<Compiled>> {
    rules.par_iter().map(|r| {
        if !matches!(r.severity.as_str(), "critical" | "high" | "medium" | "low") { bail!("rule {}: severity must be critical, high, medium or low", r.id); }
        if !matches!(r.on.as_str(), "code" | "text") { bail!("rule {}: match must be code or text", r.id); }
        Ok(Compiled {
            re: Regex::new(&format!("(?m){}", r.pattern)).with_context(|| format!("rule {}: the pattern is not valid", r.id))?,
            unless: if r.unless.is_empty() { None } else { Some(Regex::new(&r.unless).with_context(|| format!("rule {}: \"unless\" is not valid", r.id))?) },
            rule: r.clone(),
        })
    }).collect()
}

fn scan(rules: &[Compiled], src: &str, lang: Lang, path: &str) -> (Vec<Finding>, usize) {
    let x = lex(src.as_bytes(), lang);
    let code = x.mask(src.as_bytes(), &[Kind::Code]);
    let text = x.mask(src.as_bytes(), &[Kind::Code, Kind::Str]);
    let lines: Vec<&str> = src.split('\n').collect();
