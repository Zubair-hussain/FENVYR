# Lint Levels: allow

These lints exist, but by default, do nothing. For example, consider this
source:

```rust
pub fn foo() {}
```

Compiling this file produces no warnings:

```bash
$ rustc lib.rs --crate-type=lib
$
```

But this code violates the `missing_docs` lint.

These lints exist mostly to be manually turned on via configuration, as we'll
talk about later in this section.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/lints/levels.html. Licence: MIT or Apache-2.0.
