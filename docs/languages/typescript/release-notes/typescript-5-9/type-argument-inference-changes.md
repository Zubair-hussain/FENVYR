# Minimal and Updated `tsc --init`: Type Argument Inference Changes

In an effort to fix "leaks" of type variables during inference, TypeScript 5.9 may introduce changes in types and possibly new errors in some codebases.
These are hard to predict, but can often be fixed by adding type arguments to generic functions calls.
[See more details here](https://github.com/microsoft/TypeScript/pull/61668).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.9.html. Licence: CC BY 4.0, code MIT.
