//! Skills: instructions that other people wrote for Claude Code and Codex, called with /name.
//!
//! The program contains a list of popular repositories and not their texts. The first
//! call of a skill downloads its SKILL.md from GitHub, and later calls read the saved
//! copy. The list names one exact commit of every repository, so a change made there
//! later has no effect until the list itself is checked again (scripts/build_skills.py).
//!
//! A skill is only ever text for the model. Its scripts, hooks and tools are not
//! downloaded and never run.

use crate::proc::{app_dir, run, which};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::Command;
use std::sync::LazyLock;
use std::time::Duration;

#[derive(Deserialize, Serialize, Debug)]
pub struct Repo {
    pub short: String, pub repo: String, pub about: String, pub from: String, pub stars: u64, pub license: String, pub commit: String, pub total: usize,
    pub skills: Vec<Skill>,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Skill { pub call: String, pub path: String, pub about: String }

#[derive(Deserialize)]
struct Catalog { repos: Vec<Repo> }

static ALL: LazyLock<Vec<Repo>> = LazyLock::new(|| serde_json::from_str::<Catalog>(include_str!("../../skills/catalog.json")).expect("the list of skills").repos);

/// More than any real skill needs, and little enough to hold.
const LARGEST: usize = 300_000;
/// How many characters of a skill, and of a file, a model on this computer is given.
pub const ROOM: usize = 7_000;

impl Skill {
    fn name(&self) -> &str { self.call.rsplit(':').next().unwrap_or(&self.call) }
}

/// `frontend-design`, or `anthropics:frontend-design` when several repositories have one.
pub fn find(call: &str) -> Option<(&'static Repo, &'static Skill)> {
    let each = || ALL.iter().flat_map(|r| r.skills.iter().map(move |s| (r, s)));
    each().find(|(_, s)| s.call == call).or_else(|| call.split_once(':').and_then(|(short, name)| each().find(|(r, s)| r.short == short && s.name() == name)))
}

fn saved(r: &Repo, s: &Skill) -> PathBuf { app_dir().join("skills").join(&r.short).join(format!("{}-{}.md", s.name(), &r.commit[..8])) }

fn shown(r: &Repo, s: &Skill) -> Value { json!({ "call": s.call, "about": s.about, "repo": r.repo, "saved": saved(r, s).is_file() }) }

/// Without words: the repositories. With words: one repository, or the skills that fit.
pub fn list(text: &str, all: bool) -> Value {
    if all { return json!({ "skills": ALL.iter().flat_map(|r| r.skills.iter().map(|s| json!({ "call": s.call, "about": s.about }))).collect::<Vec<_>>() }); }
    let want = text.trim().trim_start_matches('/').to_lowercase();
    if want.is_empty() {
        let repos: Vec<Value> = ALL.iter().map(|r| json!({ "short": r.short, "repo": r.repo, "about": r.about, "from": r.from, "stars": r.stars, "license": r.license, "count": r.skills.len() })).collect();
        return json!({ "repos": repos, "count": ALL.iter().map(|r| r.skills.len()).sum::<usize>() });
    }
    if let Some(r) = ALL.iter().find(|r| r.short == want || r.repo.to_lowercase() == want) {
        return json!({ "repo": r.repo, "total": r.total, "skills": r.skills.iter().map(|s| shown(r, s)).collect::<Vec<_>>() });
    }
    // A word in the name counts for more than one in the description.
    let words: Vec<&str> = want.split_whitespace().collect();
    let mut hits: Vec<(usize, Value)> = ALL.iter().flat_map(|r| r.skills.iter().map(move |s| (r, s))).filter_map(|(r, s)| {
        let about = s.about.to_lowercase();
        let mut score = 0;
        for w in &words { score += if s.call.contains(w) { 3 } else if about.contains(w) { 1 } else { return None }; }
        Some((score, shown(r, s)))
    }).collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0));
    json!({ "skills": hits.into_iter().take(40).map(|h| h.1).collect::<Vec<_>>() })
}

pub fn is_repo(name: &str) -> bool { ALL.iter().any(|r| r.short == name) }

pub fn page(r: &Repo, s: &Skill) -> String { format!("https://github.com/{}/blob/{}/{}", r.repo, r.commit, s.path) }

/// The instructions of a skill. Goes to GitHub the first time only.
pub fn read(r: &Repo, s: &Skill, progress: &dyn Fn(&str)) -> Result<String> {
    let file = saved(r, s);
    if let Ok(t) = std::fs::read_to_string(&file) { return Ok(body(&t)); }
    progress(&format!("downloading the skill {} from github.com/{}", s.name(), r.repo));
    let curl = which("curl").context("curl is needed to download a skill. Install it with your package manager")?;
    let dir = app_dir();
    std::fs::create_dir_all(&dir)?;
    let url = format!("https://raw.githubusercontent.com/{}/{}/{}", r.repo, r.commit, s.path.replace(' ', "%20"));
    // `-q` must come first: it leaves your own curl settings out.
    let o = run(Command::new(curl).args(["-q", "--silent", "--show-error", "--fail", "--proto", "=https", "--max-time", "30", "--max-filesize", &LARGEST.to_string(), &url]), &dir, None, Duration::from_secs(40))?;
    if !o.ok { bail!("the skill could not be downloaded from github.com/{}: {}", r.repo, o.stderr.trim().lines().last().unwrap_or("no answer")); }
    let text = body(&o.stdout);
    if text.is_empty() || o.stdout.len() > LARGEST { bail!("the skill {} is empty or too large", s.name()); }
    std::fs::create_dir_all(file.parent().unwrap())?;
    std::fs::write(&file, &o.stdout)?;
    Ok(text)
}

/// The text below the header between two lines of dashes.
fn body(text: &str) -> String {
    let t = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let rest = t.strip_prefix("---\n").and_then(|r| r.find("\n---").map(|i| r[i + 4..].split_once('\n').map_or("", |x| x.1)));
    rest.unwrap_or(&t).trim().to_string()
}

/// What the model is told: the skill, then the request. Says whether the skill was cut.
pub fn prompt(body: &str, text: &str, room: usize) -> (String, bool) {
    let short: String = body.chars().take(room).collect();
    let cut = short.len() < body.len();
    let asked = if text.is_empty() { "Begin. If you need something from me first, ask for it." } else { text };
    (format!("<skill>\n{}\n</skill>\n\nFollow the skill above for this request:\n{asked}", short.replace("$ARGUMENTS", text)), cut)
}

pub const SYSTEM: &str = "You are Fenvyr, a careful assistant. You are given a skill: instructions written for a coding agent. Use its method and its standards to answer the user's request. You have no tools here: you cannot run commands, open other files, browse or save anything. Where the skill needs that, give the user the exact command or text to use, and never say that you did it. Answer the request itself and do not describe the skill.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin;
    use std::collections::HashSet;

    #[test] fn the_list_is_sound() {
        assert!(ALL.len() >= 90, "{} repositories", ALL.len());
        let (mut calls, mut shorts) = (HashSet::new(), HashSet::new());
        let good = |s: &str| !s.is_empty() && !s.starts_with('-') && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        for r in ALL.iter() {
            assert!(good(&r.short) && shorts.insert(&r.short), "{}", r.short);
            assert!(r.commit.len() == 40 && r.commit.chars().all(|c| c.is_ascii_hexdigit()), "{}", r.repo);
            assert!(r.repo.split('/').count() == 2 && !r.skills.is_empty() && !r.about.is_empty(), "{}", r.repo);
            for s in &r.skills {
                assert!(s.call.split(':').all(good) && calls.insert(&s.call), "{}", s.call);
                assert!(!plugin::TAKEN.contains(&s.call.as_str()), "{} belongs to Fenvyr", s.call);
                assert!(s.path.to_lowercase().ends_with("skill.md") && !s.path.contains("..") && s.path.chars().all(|c| c.is_ascii_alphanumeric() || " ._/@+-".contains(c)), "{}", s.path);
            }
        }
        for p in plugin::all().iter().filter(|p| p.bundled) { assert!(!calls.contains(&p.about.command), "{}", p.about.command); }
    }
    #[test] fn a_skill_is_found_by_both_names() {
        let (r, s) = ALL.iter().flat_map(|r| r.skills.iter().map(move |s| (r, s))).next().unwrap();
        assert_eq!(find(&s.call).unwrap().1.path, s.path);
        assert_eq!(find(&format!("{}:{}", r.short, s.name())).unwrap().1.path, s.path);
        assert!(find("no-such-skill").is_none() && find("nobody:nothing").is_none());
    }
    #[test] fn searching_looks_at_names_first() {
        let v = list("frontend design", false);
        assert!(v["skills"][0]["call"].as_str().unwrap().contains("frontend"), "{v}");
        assert!(list("zzqqxx", false)["skills"].as_array().unwrap().is_empty());
        assert_eq!(list("", false)["repos"].as_array().unwrap().len(), ALL.len());
    }
    #[test] fn the_header_is_taken_off() {
        assert_eq!(body("\u{feff}---\r\nname: a\r\ndescription: b\r\n---\r\n\r\n# Do it\r\n"), "# Do it");
        assert_eq!(body("# No header\n---\nx"), "# No header\n---\nx");
        assert_eq!(body("---\nname: a\n---"), "");
    }
    #[test] fn a_long_skill_is_cut_and_says_so() {
        let (p, cut) = prompt("Review $ARGUMENTS well", "main.rs", 100);
        assert!(!cut && p.contains("Review main.rs well") && p.ends_with("main.rs"));
        let (p, cut) = prompt(&"é".repeat(50), "", 10);
        assert!(cut && p.matches('é').count() == 10 && p.contains("Begin."));
    }
}
