# Codegen Options: no-prepopulate-passes

This flag tells the pass manager to use an empty list of passes, instead of the
usual pre-populated list of passes.

When combined with `-O --emit llvm-ir`, it can be used to see the optimized LLVM IR emitted by rustc before any optimizations are applied by LLVM.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/codegen-options/index.html. Licence: MIT or Apache-2.0.
