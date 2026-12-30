# Available Checkers

The analyzer performs checks that are categorized into families or "checkers".

The default set of checkers covers a variety of checks targeted at finding security and API usage bugs,
dead code, and other logic errors. See the `default-checkers` checkers list below.

In addition to these, the analyzer contains a number of `alpha-checkers` (aka *alpha* checkers).
These checkers are under development and are switched off by default. They may crash or emit a higher number of false positives.

The `debug-checkers` package contains checkers for analyzer developers for debugging purposes.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/checkers.html. Licence: Apache-2.0 with LLVM exceptions.
