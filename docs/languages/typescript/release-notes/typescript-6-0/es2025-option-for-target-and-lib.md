# Less Context-Sensitivity on `this`-less Functions: es2025 option for target and lib

TypeScript 6.0 adds support for the `es2025` option for both `target` and `lib`.
While there are no new JavaScript language features in ES2025, this new target adds new types for built-in APIs (e.g. `RegExp.escape`), and moves a few declarations from `esnext` into `es2025` (e.g. `Promise.try`, `Iterator` methods, and `Set` methods).
Work to enable [the new target](https://github.com/microsoft/TypeScript/pull/63046) was contributed thanks to [Kenta Moriuchi](https://github.com/petamoriken).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 6.0.html. Licence: CC BY 4.0, code MIT.
