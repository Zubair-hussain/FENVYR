//! One engine, two front doors: the command line calls `Engine::call` directly,
//! and `serve` offers the same calls as JSON lines for the Go interface.
//!
//!   in:  {"id":1,"method":"search","params":{"text":"login"}}
//!   out: {"id":1,"event":"progress","data":"..."}   zero or more
//!        {"id":1,"result":{...}}  or  {"id":1,"error":"..."}

use crate::diag::{self, Diagnostic};
use crate::fix::{self, Fixer, Goal, Outcome};
use crate::index::{read_text, Index, Stats};
use crate::lang::Lang;
use crate::model::{best, installed, Model};
use crate::{audit, create, docs, plugin};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub struct Engine { root: PathBuf, ix: Option<Index>, stats: Option<Stats>, model: Option<Model>, cancel: Arc<AtomicBool>, talk: Vec<(bool, String)> }

type Emit<'a> = &'a (dyn Fn(&str, Value) + Sync);

impl Engine {
