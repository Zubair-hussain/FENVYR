//! Plugins: a folder with a `plugin.json`. Three kinds:
//!
//!   audit   adds rules to /sightaud (a rules.json file, no code)
//!   prompt  adds a command that asks the local model a prepared question
//!   run     adds a command that starts a program from the plugin's folder
//!
//! Bundled plugins are built into the program. Others live in
//! ~/.fenvyr/plugins and are only ever added by the user, from the terminal.
//! A plugin inside a project folder is never loaded: opening someone's code
//! must not run it.

use crate::proc::app_dir;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Manifest {
    pub name: String, pub version: String, pub about: String, pub author: String, pub license: String,
    pub kind: String, pub command: String, pub args: String,
    #[serde(skip_serializing)] pub rules: String,
    /// An audit that only runs by its own name, and not as a part of /sightaud.
    #[serde(skip_serializing)] pub alone: bool,
    /// "words" for the general model, which writes better. Otherwise the coding model.
    #[serde(skip_serializing)] pub model: String,
    #[serde(skip_serializing)] pub system: String,
    #[serde(skip_serializing)] pub prompt: String,
    #[serde(skip_serializing)] pub run: Vec<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Plugin {
    #[serde(flatten)] pub about: Manifest,
    pub bundled: bool,
    pub on: bool,
    #[serde(skip)] pub dir: PathBuf,
    #[serde(skip)] pub rules_json: String,
}

/// Names a plugin may not take, because the program already uses them.
pub const TAKEN: &[&str] = &["index", "search", "find", "symbol", "errors", "fix", "undo", "explain", "ask", "chat", "docs", "trust", "untrust", "models", "model", "status", "serve", "image", "edit", "video", "plugin", "plugins", "clear", "help", "quit", "exit", "app", "cancel", "skills", "watchdog", "connect", "disconnect", "update", "browse", "figma", "canva", "openai", "claude", "github", "gitlab", "notion", "slack"];

const BUNDLED: &[(&str, &str)] = &[
    (include_str!("../../plugins/sightaud/plugin.json"), include_str!("../../plugins/sightaud/rules.json")),
    (include_str!("../../plugins/review/plugin.json"), ""),
    (include_str!("../../plugins/tests/plugin.json"), ""),
    (include_str!("../../plugins/architect/plugin.json"), ""),
    (include_str!("../../plugins/diagram/plugin.json"), ""),
    (include_str!("../../plugins/seo/plugin.json"), include_str!("../../plugins/seo/rules.json")),
    (include_str!("../../plugins/access/plugin.json"), include_str!("../../plugins/access/rules.json")),
    (include_str!("../../plugins/humanize/plugin.json"), ""),
    (include_str!("../../plugins/post/plugin.json"), ""),
    (include_str!("../../plugins/picture/plugin.json"), ""),
    (include_str!("../../plugins/storyboard/plugin.json"), ""),
    (include_str!("../../plugins/youtube/plugin.json"), ""),
];

#[cfg(test)]
pub fn bundled_rules() -> Vec<&'static str> { BUNDLED.iter().map(|b| b.1).filter(|r| !r.is_empty()).collect() }

fn dir() -> PathBuf { app_dir().join("plugins") }
fn off_file() -> PathBuf { app_dir().join("plugins-off.json") }
fn off() -> Vec<String> { std::fs::read(off_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }

fn check(m: &Manifest) -> Result<()> {
    let good = |s: &str| s.len() <= 32 && s.starts_with(|c: char| c.is_ascii_lowercase()) && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !good(&m.name) { bail!("\"name\" must be small letters, digits and dashes, such as my-rules"); }
    if !good(&m.command) { bail!("\"command\" must be small letters, digits and dashes, such as my-rules"); }
    if TAKEN.contains(&m.command.as_str()) { bail!("the command /{} already belongs to Fenvyr. Choose another", m.command); }
    if !matches!(m.model.as_str(), "" | "code" | "words") { bail!("\"model\" must be code or words"); }
    match m.kind.as_str() {
        "audit" if m.rules.is_empty() => bail!("an audit plugin needs \"rules\", the name of its rules file"),
        "prompt" if m.prompt.is_empty() => bail!("a prompt plugin needs \"prompt\""),
        "run" if m.run.is_empty() => bail!("a run plugin needs \"run\", such as [\"python\", \"{{plugin}}/main.py\"]"),
        "audit" | "prompt" | "run" => Ok(()),
        k => bail!("\"kind\" is \"{k}\", but it must be audit, prompt or run"),
    }
}

/// Reads and checks one plugin folder.
pub fn read(from: &Path) -> Result<Plugin> {
    let text = std::fs::read_to_string(from.join("plugin.json")).with_context(|| format!("there is no plugin.json in {}", from.display()))?;
    let about: Manifest = serde_json::from_str(&text).context("plugin.json is not valid")?;
    check(&about)?;
    let mut rules_json = String::new();
    if about.kind == "audit" {
        if Path::new(&about.rules).components().count() != 1 || about.rules.contains("..") { bail!("\"rules\" must be a file in the plugin's own folder"); }
        rules_json = std::fs::read_to_string(from.join(&about.rules)).with_context(|| format!("cannot read {}", about.rules))?;
        crate::audit::compile(&crate::audit::parse(&rules_json)?)?;
    }
    Ok(Plugin { about, bundled: false, on: true, dir: from.to_path_buf(), rules_json })
}

pub fn all() -> Vec<Plugin> {
    let off = off();
    let mut v: Vec<Plugin> = BUNDLED.iter().map(|(m, r)| Plugin { about: serde_json::from_str(m).expect("bundled plugin"), bundled: true, on: true, dir: PathBuf::new(), rules_json: r.to_string() }).collect();
    let mut own: Vec<Plugin> = std::fs::read_dir(dir()).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).filter_map(|e| read(&e.path()).ok()).collect();
    own.sort_by(|a, b| a.about.name.cmp(&b.about.name));
    for p in own { if !v.iter().any(|q| q.about.name == p.about.name || q.about.command == p.about.command) { v.push(p); } }
    for p in &mut v { p.on = !off.contains(&p.about.name); }
    v
}

pub fn command(name: &str) -> Result<Plugin> {
    let p = all().into_iter().find(|p| p.about.command == name).with_context(|| format!("unknown command {name}"))?;
    if !p.on { bail!("the plugin {0} is switched off. Switch it on with: plugin on {0}", p.about.name); }
    Ok(p)
}

/// Installs a copy, so later changes to the original do not take effect unseen.
pub fn add(from: &Path) -> Result<Plugin> {
    let p = read(from)?;
    if let Some(q) = all().iter().find(|q| q.about.name == p.about.name || q.about.command == p.about.command) {
        bail!("{} is already installed{}", q.about.name, if q.bundled { " with Fenvyr" } else { ". Remove it first" });
    }
    let to = dir().join(&p.about.name);
    if to.exists() { std::fs::remove_dir_all(&to)?; }
    let mut bytes = 0;
    for e in ignore::WalkBuilder::new(from).follow_links(false).build().flatten().filter(|e| e.file_type().is_some_and(|t| t.is_file())) {
        bytes += e.metadata().map_or(0, |m| m.len());
        if bytes > 50_000_000 { let _ = std::fs::remove_dir_all(&to); bail!("the plugin is larger than 50 MB"); }
        let t = to.join(e.path().strip_prefix(from)?);
        std::fs::create_dir_all(t.parent().unwrap())?;
        std::fs::copy(e.path(), t)?;
    }
    read(&to)
}

pub fn remove(name: &str) -> Result<()> {
    let p = all().into_iter().find(|p| p.about.name == name).with_context(|| format!("no plugin is called {name}"))?;
    if p.bundled { bail!("{name} comes with Fenvyr. Switch it off with: plugin off {name}"); }
    std::fs::remove_dir_all(dir().join(&p.about.name))?;
    Ok(())
}

pub fn switch(name: &str, on: bool) -> Result<()> {
    if !all().iter().any(|p| p.about.name == name) { bail!("no plugin is called {name}"); }
    let mut o = off();
    o.retain(|n| n != name);
    if !on { o.push(name.into()); }
    std::fs::create_dir_all(app_dir())?;
    std::fs::write(off_file(), serde_json::to_vec(&o)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn made(json: &str, rules: &str) -> Result<Plugin> {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("plugin.json"), json).unwrap();
        std::fs::write(d.path().join("rules.json"), rules).unwrap();
        read(d.path())
    }
    #[test] fn bundled_plugins_are_valid() {
        for (m, r) in BUNDLED {
            let m: Manifest = serde_json::from_str(m).unwrap();
            check(&m).unwrap();
            assert_eq!(m.kind == "audit", !r.is_empty(), "{}", m.name);
            // The website and the README give this number.
            if m.name == "sightaud" { assert_eq!(crate::audit::parse(r).unwrap().len(), 56); }
        }
        let mut names: Vec<_> = BUNDLED.iter().map(|(m, _)| serde_json::from_str::<Manifest>(m).unwrap().command).collect();
        names.sort(); names.dedup();
        assert_eq!(names.len(), BUNDLED.len());
    }
    #[test] fn bad_plugins_are_refused_with_a_reason() {
        let e = |j: &str, r: &str| format!("{:#}", made(j, r).unwrap_err());
        assert!(e(r#"{"name":"a","command":"fix","kind":"prompt","prompt":"x"}"#, "").contains("already belongs"));
        assert!(e(r#"{"name":"../a","command":"a","kind":"prompt","prompt":"x"}"#, "").contains("name"));
        assert!(e(r#"{"name":"a","command":"a","kind":"audit","rules":"../rules.json"}"#, "[]").contains("own folder"));
        assert!(e(r#"{"name":"a","command":"a","kind":"audit","rules":"rules.json"}"#, r#"[{"id":"Z1","languages":["go"],"severity":"high","title":"t","fix":"f","match":"code","pattern":"("}]"#).contains("Z1"));
        assert!(e(r#"{"name":"a","command":"a","kind":"magic"}"#, "").contains("magic"));
        assert!(made(r#"{"name":"a","command":"a","kind":"prompt","prompt":"x {text}"}"#, "").is_ok());
    }
}
