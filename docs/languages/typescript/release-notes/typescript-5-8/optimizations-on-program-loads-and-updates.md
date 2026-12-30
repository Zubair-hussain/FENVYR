# Granular Checks for Branches in Return Expressions: Optimizations on Program Loads and Updates

TypeScript 5.8 introduces a number of optimizations that can both improve the time to build up a program, and also to update a program based on a file change in either `--watch` mode or editor scenarios.

First, TypeScript now [avoids array allocations that would be involved while normalizing paths](https://github.com/microsoft/TypeScript/pull/60812).
Typically, path normalization would involve segmenting each portion of a path into an array of strings, normalizing the resulting path based on relative segments, and then joining them back together using a canonical separator.
For projects with many files, this can be a significant and repetitive amount of work.
TypeScript now avoids allocating an array, and operates more directly on indexes of the original path.

Additionally, when edits are made that don't change the fundamental structure of a project, [TypeScript now avoids re-validating the options provided to it](https://github.com/microsoft/TypeScript/pull/60754) (e.g. the contents of a `tsconfig.json`).
This means, for example, that a simple edit might not require checking that the output paths of a project don't conflict with the input paths.
Instead, the results of the last check can be used.
This should make edits in large projects feel more responsive.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.8.html. Licence: CC BY 4.0, code MIT.
