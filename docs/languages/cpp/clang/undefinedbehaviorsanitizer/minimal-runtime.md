# UndefinedBehaviorSanitizer: Minimal Runtime

There is a minimal UBSan runtime available suitable for use in production
environments. This runtime has a small attack surface. It only provides very
basic issue logging and deduplication, and does not support `-fsanitize=vptr`
checking.

To use the minimal runtime, add `-fsanitize-minimal-runtime` to the clang
command line options. For example, if you're used to compiling with
`-fsanitize=undefined`, you could enable the minimal runtime with
`-fsanitize=undefined -fsanitize-minimal-runtime`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
