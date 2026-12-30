# Command-line Arguments: --cfg: configure the compilation environment

This flag can turn on or off various `#[cfg]` settings for [conditional
compilation](../reference/conditional-compilation.md).

The value can either be a single identifier or two identifiers separated by `=`.

For examples, `--cfg 'verbose'` or `--cfg 'feature="serde"'`. These correspond
to `#[cfg(verbose)]` and `#[cfg(feature = "serde")]` respectively.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/command-line-arguments.html. Licence: MIT or Apache-2.0.
