# Instrumentation-based Code Coverage: -C instrument-coverage=<options>

- `-C instrument-coverage=no` (or `n`/`off`/`false`):
  Don't enable coverage instrumentation. No functions will be instrumented for coverage.
  - This is the same as not using the `-C instrument-coverage` flag at all.
- `-C instrument-coverage=yes` (or `y`/`on`/`true`):
  Enable coverage instrumentation with the default behaviour.
  Currently this instruments all functions, including unused functions and unused generics.
  - This is the same as `-C instrument-coverage` with no value.

### Other values

- `-C instrument-coverage=all`:
  Currently an alias for `yes`, but may behave differently in the future if
  more fine-grained coverage options are added.
  Using this value is currently not recommended.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/instrument-coverage.html. Licence: MIT or Apache-2.0.
