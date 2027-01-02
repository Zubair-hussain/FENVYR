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
    /// For pages there is also "tag", where `unless` is looked for in the whole
    /// tag, and "missing", which reports a page that does not have the pattern.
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
        if !matches!(r.on.as_str(), "code" | "text" | "tag" | "missing") { bail!("rule {}: match must be code, text, tag or missing", r.id); }
        Ok(Compiled {
            re: Regex::new(&format!("(?m){}", r.pattern)).with_context(|| format!("rule {}: the pattern is not valid", r.id))?,
            unless: if r.unless.is_empty() { None } else { Some(Regex::new(&r.unless).with_context(|| format!("rule {}: \"unless\" is not valid", r.id))?) },
            rule: r.clone(),
        })
    }).collect()
}

/// A page without its comments and without what is inside scripts and styles.
/// Everything stays at its place, so positions are still right.
fn markup(src: &str) -> String {
    static OUT: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"(?is)<!--.*?-->|<script\b[^>]*>(.*?)</script>|<style\b[^>]*>(.*?)</style>").unwrap());
    let mut b = src.as_bytes().to_vec();
    for c in OUT.captures_iter(src) {
        let m = c.get(1).or_else(|| c.get(2)).or_else(|| c.get(0)).unwrap();
        for x in &mut b[m.range()] { if *x != b'\n' { *x = b' '; } }
    }
    String::from_utf8(b).unwrap_or_default()
}

fn scan(rules: &[Compiled], src: &str, lang: Lang, path: &str) -> (Vec<Finding>, usize) {
    let x = lex(src.as_bytes(), lang);
    let code = x.mask(src.as_bytes(), &[Kind::Code]);
    let text = x.mask(src.as_bytes(), &[Kind::Code, Kind::Str]);
    let lines: Vec<&str> = src.split('\n').collect();
    let code_lines: Vec<&str> = code.split('\n').collect();
    let starts: Vec<usize> = std::iter::once(0).chain(src.bytes().enumerate().filter(|(_, b)| *b == b'\n').map(|(i, _)| i + 1)).collect();
    let low = path.to_lowercase();
    let test_file = low.split('/').any(|p| matches!(p, "test" | "tests" | "__tests__" | "testdata" | "fixtures" | "examples")) || low.contains("_test.") || low.contains(".test.") || low.contains(".spec.") || low.rsplit('/').next().is_some_and(|n| n.starts_with("test_"));
    // Rust keeps its tests in the same file, below this marker.
    let tests_from = if lang == Rust { lines.iter().position(|l| l.trim() == "#[cfg(test)]").unwrap_or(usize::MAX) } else { usize::MAX };
    let (mut out, mut suppressed): (Vec<Finding>, usize) = (vec![], 0);
    let tags = if !rules.iter().any(|c| matches!(c.rule.on.as_str(), "tag" | "missing")) { String::new() } else if lang == Lang::Html { markup(src) } else { text.clone() };
    static PAGE: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"(?i)<!doctype html|<html\b").unwrap());
    for c in rules.iter().filter(|c| c.rule.languages.contains(&lang)) {
        if c.rule.on == "missing" {
            // Only whole pages: a part of a page does not need a title of its own.
            let Some(m) = PAGE.find(&tags) else { continue };
            if c.re.is_match(&tags) || c.unless.as_ref().is_some_and(|u| u.is_match(&tags)) { continue; }
            if src.lines().any(|l| l.split_once("sightaud:ignore").is_some_and(|(_, r)| r.contains(&c.rule.id))) { suppressed += 1; continue; }
            let li = starts.partition_point(|&s| s <= m.start()) - 1;
            out.push(Finding { rule: c.rule.id.clone(), severity: c.rule.severity.clone(), cwe: c.rule.cwe, title: c.rule.title.clone(), fix: c.rule.fix.clone(), file: path.into(), line: li as u32 + 1, text: clip(lines[li]), in_test: test_file });
            continue;
        }
        let hay = match c.rule.on.as_str() { "text" => &text, "tag" => &tags, _ => &code };
        for caps in c.re.captures_iter(hay) {
            let m = caps.get(0).unwrap();
            // Skip leading blanks so the line number points at the code.
            let at = m.start() + m.as_str().len() - m.as_str().trim_start().len();
            let li = starts.partition_point(|&s| s <= at) - 1;
            let raw = lines[li];
            if c.unless.as_ref().is_some_and(|u| u.is_match(if c.rule.on == "tag" { m.as_str() } else { raw })) { continue; }
            if c.rule.id == "C006" && caps.get(1).map(|x| x.as_str()) != caps.get(2).map(|x| x.as_str()) { continue; }
            let hushed = |l: &str| l.split_once("sightaud:ignore").is_some_and(|(_, r)| { let r = r.trim(); r.is_empty() || r.contains(&c.rule.id) || !r.chars().any(|c| c.is_ascii_digit()) });
            if hushed(raw) || (li > 0 && code_lines[li - 1].trim().is_empty() && hushed(lines[li - 1])) { suppressed += 1; continue; }
            if out.last().is_some_and(|f: &Finding| f.rule == c.rule.id && f.line == li as u32 + 1) { continue; }
            // Never print a secret back out into a report that gets shared.
            let shown = if c.rule.cwe == 798 { "(hidden: this line holds a secret)".into() } else { clip(raw) };
            out.push(Finding { rule: c.rule.id.clone(), severity: c.rule.severity.clone(), cwe: c.rule.cwe, title: c.rule.title.clone(), fix: c.rule.fix.clone(), file: path.into(), line: li as u32 + 1, text: shown, in_test: test_file || li >= tests_from });
        }
    }
    (out, suppressed)
}

pub fn rank(sev: &str) -> u8 { match sev { "critical" => 0, "high" => 1, "medium" => 2, _ => 3 } }

pub fn audit(rules: &[Rule], root: &Path, ix: &Index, under: Option<&str>, include_tests: bool) -> Result<Audit> {
    let compiled = compile(rules)?;
    let under = under.map(|u| u.replace('\\', "/")).map(|u| u.trim_start_matches("./").trim_end_matches('/').to_string()).filter(|u| !u.is_empty() && u != ".");
    let files: Vec<_> = ix.files.iter().filter(|f| under.as_ref().is_none_or(|u| f.path == *u || f.path.starts_with(&format!("{u}/")))).collect();
    let parts: Vec<_> = files.par_iter().filter_map(|f| Some(scan(&compiled, &read_text(&root.join(&f.path)).ok()?, f.lang, &f.path))).collect();
    let suppressed = parts.iter().map(|p| p.1).sum();
    let mut findings: Vec<Finding> = parts.into_iter().flat_map(|p| p.0).filter(|f| include_tests || !f.in_test).collect();
    findings.sort_by(|a, b| (rank(&a.severity), &a.file, a.line, &a.rule).cmp(&(rank(&b.severity), &b.file, b.line, &b.rule)));
    let mut counts: BTreeMap<String, usize> = ["critical", "high", "medium", "low"].iter().map(|s| (s.to_string(), 0)).collect();
    for f in &findings { *counts.entry(f.severity.clone()).or_default() += 1; }
    Ok(Audit { findings, counts, files: files.len(), lines: files.iter().map(|f| f.lines as u64).sum(), rules: rules.len(), suppressed })
}

/// SARIF, the format GitHub code scanning reads.
pub fn sarif(a: &Audit, rules: &[Rule]) -> serde_json::Value {
    let level = |s: &str| match s { "critical" | "high" => "error", "medium" => "warning", _ => "note" };
    json!({ "version": "2.1.0", "$schema": "https://json.schemastore.org/sarif-2.1.0.json", "runs": [{
        "tool": { "driver": { "name": "Fenvyr sightaud", "version": env!("CARGO_PKG_VERSION"),
            "rules": rules.iter().map(|r| json!({ "id": r.id, "shortDescription": { "text": r.title }, "help": { "text": r.fix }, "properties": { "tags": if r.cwe == 0 { vec![] } else { vec![format!("external/cwe/cwe-{:03}", r.cwe)] } } })).collect::<Vec<_>>() } },
        "results": a.findings.iter().map(|f| json!({ "ruleId": f.rule, "level": level(&f.severity), "message": { "text": format!("{}. {}", f.title, f.fix) },
            "locations": [{ "physicalLocation": { "artifactLocation": { "uri": f.file }, "region": { "startLine": f.line } } }] })).collect::<Vec<_>>() }] })
}

pub fn markdown(a: &Audit) -> String {
    let c = |s: &str| a.counts.get(s).copied().unwrap_or(0);
    let mut s = format!("# Fenvyr audit\n\n{} files and {} lines checked with {} rules.\n\n| Critical | High | Medium | Low |\n|---|---|---|---|\n| {} | {} | {} | {} |\n\n", a.files, a.lines, a.rules, c("critical"), c("high"), c("medium"), c("low"));
    for f in &a.findings {
        s += &format!("### {}: {} (`{}`{})\n\n`{}:{}`\n\n```text\n{}\n```\n\n**Fix:** {}\n\n", f.severity.to_uppercase(), f.title, f.rule, if f.cwe == 0 { String::new() } else { format!(", CWE-{}", f.cwe) }, f.file, f.line, f.text.replace("```", "'''"), f.fix);
    }
    s + "These are pattern checks. They show where to look; a clean result does not prove the project is safe.\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use Lang::*;
    fn rules() -> Vec<Rule> { parse(include_str!("../../plugins/sightaud/rules.json")).unwrap() }
    fn scan(src: &str, lang: Lang, path: &str) -> (Vec<Finding>, usize) {
        static C: std::sync::LazyLock<Vec<Compiled>> = std::sync::LazyLock::new(|| compile(&rules()).unwrap());
        super::scan(&C, src, lang, path)
    }
    #[test] fn every_rule_catches_its_bad_example_and_not_the_good_one() {
        let all: Vec<Rule> = crate::plugin::bundled_rules().into_iter().flat_map(|r| parse(r).unwrap()).collect();
        let compiled = compile(&all).unwrap();
        let scan = |src: &str, lang: Lang, path: &str| super::scan(&compiled, src, lang, path);
        for r in &all {
            // The mark keeps the rules file itself from being flagged.
            let (bad, good) = (r.bad.replace('¦', ""), r.good.replace('¦', ""));
            assert!(!bad.is_empty() && !good.is_empty(), "{} needs both examples", r.id);
            for &l in &r.languages {
                let ids = |s: &str| scan(s, l, "a").0.into_iter().map(|f| f.rule).collect::<Vec<_>>();
                assert!(ids(&bad).contains(&r.id), "{} misses {bad:?} in {l:?}", r.id);
                assert!(!ids(&good).contains(&r.id), "{} wrongly flags {good:?} in {l:?}", r.id);
            }
        }
        let mut ids: Vec<_> = all.iter().map(|r| &r.id).collect();
        ids.sort(); ids.dedup();
        assert_eq!(ids.len(), all.len());
    }
    #[test] fn pages_are_read_without_comments_and_scripts() {
        let seo = compile(&parse(include_str!("../../plugins/seo/rules.json")).unwrap()).unwrap();
        let ids = |s: &str| super::scan(&seo, s, Html, "a.html").0.into_iter().map(|f| (f.rule, f.line)).collect::<Vec<_>>();
        let has = |s: &str, id: &str| ids(s).iter().any(|(r, _)| r == id);
        assert!(has("<html><!-- <title>Fox</title> --></html>", "E001"));
        assert!(has("<html><script>const a = '<title>Fox</title>'</script></html>", "E001"));
        assert!(!has("<html><title>\n  きつね</title></html>", "E001"));
        // A part of a page, and a page that only leads to another one, need none of this.
        assert!(ids("<p>Foxes</p>").is_empty());
        assert!(ids("<html><meta http-equiv=\"refresh\" content=\"0;url=/fox\"></html>").is_empty());
        assert!(!has("<html>\n<!-- sightaud:ignore E001 -->\n</html>", "E001"));
        // A tag can be longer than one line, and the finding names the line where it starts.
        assert!(!has("<img src=\"a.png\"\n alt=\"A fox\">", "E014"));
        assert_eq!(ids("<p>é</p>\n\n<img\n src=\"a.png\">"), [("E014".to_string(), 3)]);
    }
    #[test] fn comments_and_ignores_are_respected() {
        assert!(scan("// eval(x)\n", JavaScript, "a.js").0.is_empty());
        let (f, n) = scan("eval(x) // sightaud:ignore J001\neval(y) // sightaud:ignore J999\n", JavaScript, "a.js");
        assert_eq!((f.len(), f[0].line, n), (1, 2, 1));
        assert_eq!(scan("// sightaud:ignore\neval(x)\n", JavaScript, "a.js").1, 1);
    }
    #[test] fn secrets_are_never_printed() {
        let s = concat!("pass", "word = \"hunter2hunter\"");
        assert!(!format!("{:?}", scan(s, Python, "a.py").0).contains("hunter2"));
    }
    #[test] fn test_code_is_marked() {
        let f = scan("fn a() { b().unwrap(); }\n#[cfg(test)]\nmod t { fn c() { d().unwrap(); } }", Rust, "src/a.rs").0;
        assert_eq!(f.iter().map(|f| f.in_test).collect::<Vec<_>>(), [false, true]);
    }
}
