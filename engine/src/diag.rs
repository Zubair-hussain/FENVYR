//! Finding errors: compiler output, syntax parsers and built-in checks, all
//! turned into one `Diagnostic` type.
//!
//! Checks come in two groups. Syntax checks only read files. Build checks
//! (cargo, go, tsc) can run code that belongs to the project, such as a
//! build.rs, so they only run in folders the user has marked as trusted.

