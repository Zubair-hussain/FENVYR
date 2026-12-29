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
    #[serde(skip_serializing)] pub system: String,
    #[serde(skip_serializing)] pub prompt: String,
    #[serde(skip_serializing)] pub run: Vec<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Plugin {
    #[serde(flatten)] pub about: Manifest,
    pub bundled: bool,
    pub on: bool,
