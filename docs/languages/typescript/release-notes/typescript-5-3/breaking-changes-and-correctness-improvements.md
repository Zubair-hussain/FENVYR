# Import Attributes: Breaking Changes and Correctness Improvements

### `lib.d.ts` Changes

Types generated for the DOM may have an impact on your codebase.
For more information, [see the DOM updates for TypeScript 5.3](https://github.com/microsoft/TypeScript/pull/55798).

### Checks for `super` Accesses on Instance Properties

TypeScript 5.3 now detects when the declaration referenced by a `super.` property access is a class field and issues an error.
This prevents errors that might occur at runtime.

[See more on this change here](https://github.com/microsoft/TypeScript/pull/54056).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.3.html. Licence: CC BY 4.0, code MIT.
