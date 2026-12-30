# Easier Implicit Returns for `undefined`-Returning Functions: typeRoots Are Consulted In Module Resolution

When TypeScript's specified module lookup strategy is unable to resolve a path, it will now resolve packages relative to the specified `typeRoots`.

See [this pull request](https://github.com/microsoft/TypeScript/pull/51715) for more details.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.1.html. Licence: CC BY 4.0, code MIT.
