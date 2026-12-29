mod audit;
mod create;
mod diag;
mod docs;
mod fix;
mod index;
mod lang;
mod model;
mod plugin;
mod proc;
mod serve;

use serde_json::{json, Map, Value};
use std::io::Read;
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};

const HELP: &str = "fenvyr-engine: a local assistant for code, pictures and video. Nothing you give it leaves this computer.

Usage: fenvyr-engine [--root DIR] [--json] COMMAND

  index                       read the project (only changed files after the first time)
  search WORDS                ranked search: \"where is the login token checked\"
  find TEXT [--regex]         exact text search
  symbol NAME                 where a function or type is defined
  errors [FILE]               find errors with every checker that applies
  fix FILE:LINE | --all       fix errors; each change is checked and can be undone
  fix --run \"CMD\"             fix code until a command (such as your tests) passes
  undo                        take back the newest fix
  explain FILE:LINE | TEXT    explain a line of code or a pasted error (- reads stdin)
  ask QUESTION                ask about the project
  chat TEXT                   talk about anything
  talk TEXT                   the same, but it chooses between chat, code, picture and video
  image TEXT                  draw a picture (--four-k, --shape wide|tall|square, --seed N)
  edit [PICTURE] TEXT         change a picture; without a name, the newest one
  video TEXT                  a short film from drawn pictures (--seconds N, --music FILE)
  video TEXT --pictures A,B   the same, from pictures you have
  plugins                     list plugins; plugin add FOLDER | remove | on | off NAME
  sightaud [PATH]             security and quality audit (a plugin)
  docs QUERY | docs --add DIR offline documentation
  trust | untrust             allow builds here, which can run the project's code
  models                      list installed models
  serve                       JSON lines on stdin and stdout, for user interfaces

Options: --limit N  --model NAME  --methods compiler,patch,context,loop
         --at FILE:LINE  --tests (audit test code too)  --format text|md|sarif
         --fail-on critical|high|medium|low  --no-model";

fn many(n: &Value, word: &str) -> String { format!("{n} {word}{}", if n == 1 { "" } else { "s" }) }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(match run(args) { Ok(c) => c, Err(e) => { eprintln!("error: {e:#}"); 2 } });
}

