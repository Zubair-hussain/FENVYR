# Source-based Code Coverage: Introduction

This document explains how to use clang's source-based code coverage feature.
It's called "source-based" because it operates on AST and preprocessor
information directly. This allows it to generate very precise coverage data.

Clang ships two other code coverage implementations:

- `SanitizerCoverage` - A low-overhead tool meant for use alongside the
  various sanitizers. It can provide up to edge-level coverage.
- gcov - A GCC-compatible coverage implementation which operates on DebugInfo.
  This is enabled by `-ftest-coverage` or `--coverage`.

From this point onwards "code coverage" will refer to the source-based kind.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SourceBasedCodeCoverage.html. Licence: Apache-2.0 with LLVM exceptions.
