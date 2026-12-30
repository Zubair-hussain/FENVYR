# ES6 Modules: --noEmitHelpers command line option

The TypeScript compiler emits a few helpers like `__extends` when needed.
The helpers are emitted in every file they are referenced in.
If you want to consolidate all helpers in one place, or override the default behavior, use [`noEmitHelpers`](/tsconfig#noEmitHelpers) to instruct the compiler not to emit them.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 1.5.html. Licence: CC BY 4.0, code MIT.
