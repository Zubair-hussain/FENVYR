//! One engine, two front doors: the command line calls `Engine::call` directly,
//! and `serve` offers the same calls as JSON lines for the Go interface.
//!
//!   in:  {"id":1,"method":"search","params":{"text":"login"}}
//!   out: {"id":1,"event":"progress","data":"..."}   zero or more
//!        {"id":1,"result":{...}}  or  {"id":1,"error":"..."}

