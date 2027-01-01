# engine/src/diag.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Finding errors: compiler output, syntax parsers and built-in checks, all turned into one `Diagnostic` type.  Checks come in two groups. Syntax checks only read files. Build checks (cargo, go, tsc) can run code that belongs to the project, such as a build.rs, so they only run in folders the user has marked as trusted.

## Functions

- [`is_error`](../source/engine-diag-is-error.md) 
- [`key`](../source/engine-diag-key.md) Identity that survives lines moving around it.
- [`trust_file`](../source/engine-diag-trust-file.md) 
- [`canonical`](../source/engine-diag-canonical.md) 
- [`is_trusted`](../source/engine-diag-is-trusted.md) 
- [`set_trusted`](../source/engine-diag-set-trusted.md) 
- [`check`](../source/engine-diag-check.md) Runs every check that applies. `only` limits it to one file and the build it belongs to. The result can still name…
- [`diag`](../source/engine-diag-diag.md) 
- [`builtin`](../source/engine-diag-builtin.md) Unclosed strings, comments and brackets. Needs no toolchain at all.
- [`json_error`](../source/engine-diag-json-error.md) Files that may hold comments or a last comma, such as tsconfig.json, are left alone.
- [`count`](../source/engine-diag-count.md) 
- [`syntax`](../source/engine-diag-syntax.md) 
- [`cargo`](../source/engine-diag-cargo.md) 
- [`prepend_path`](../source/engine-diag-prepend-path.md) 
- [`parse_rustc`](../source/engine-diag-parse-rustc.md) 
- [`go`](../source/engine-diag-go.md) 
- [`tsc_check`](../source/engine-diag-tsc-check.md) 
- [`parse_gnu`](../source/engine-diag-parse-gnu.md) `file:line:col: error: message`, used by gcc, clang, go and javac.
- [`relative`](../source/engine-diag-relative.md) Project-relative path, or None for files outside the project.
- [`trace`](../source/engine-diag-trace.md) Pulls every file:line out of a pasted error, panic or stack trace and matches it to a file in the project.

[engine/src/diag.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
