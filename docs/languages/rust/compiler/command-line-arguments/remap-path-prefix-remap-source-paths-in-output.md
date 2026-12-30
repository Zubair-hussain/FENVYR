# Command-line Arguments: --remap-path-prefix: remap source paths in output

Remap source path prefixes in all output, including compiler diagnostics,
debug information, macro expansions, etc. It takes a value of the form `FROM=TO`
where a path prefix equal to `FROM` is rewritten to the value `TO`. This flag may be
specified multiple times.

Refer to the [Remap source paths](remap-source-paths.md) section of this book for
further details and explanation.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/command-line-arguments.html. Licence: MIT or Apache-2.0.
