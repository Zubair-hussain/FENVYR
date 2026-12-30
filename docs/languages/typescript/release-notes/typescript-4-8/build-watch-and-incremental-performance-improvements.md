# Improved Intersection Reduction, Union Compatibility, and Narrowing: --build, --watch, and --incremental Performance Improvements

TypeScript 4.8 introduces several optimizations that should speed up scenarios around `--watch` and `--incremental`, along with project references builds using `--build`.
For example, TypeScript is now able to avoid spending time updating timestamps during no-op changes in `--watch` mode, which makes rebuilds faster and avoids messing with other build tools that might be watching for TypeScript's output.
Many other optimizations where we're able to reuse information across `--build`, `--watch`, and `--incremental` have been introduced as well.

How big are these improvements?
Well, on a fairly large internal codebase, we've seen time reductions on the order of 10%-25% on many simple common operations, with around 40% time reductions in no-change scenarios.
We've seen similar results on the TypeScript codebase as well.

You can see [the changes, along with the performance results on GitHub](https://github.com/microsoft/TypeScript/pull/48784).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.8.html. Licence: CC BY 4.0, code MIT.
