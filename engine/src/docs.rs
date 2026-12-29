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

