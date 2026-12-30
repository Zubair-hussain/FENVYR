# Codegen Options: force-frame-pointers

This flag forces the use of frame pointers. It takes one of the following
values:

* `y`, `yes`, `on`, `true` or no value: force-enable frame pointers.
* `n`, `no`, `off` or `false`: do not force-enable frame pointers. This does
  not necessarily mean frame pointers will be removed.

The default behaviour, if frame pointers are not force-enabled, depends on the
target.

#### Implementation notes

On s390x targets, frame pointers cannot be used to walk the stack. Instead of enabling frame
pointers, this flag enables the `backchain`, which stores a pointer to the caller's frame in each
function's frame.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/codegen-options/index.html. Licence: MIT or Apache-2.0.
