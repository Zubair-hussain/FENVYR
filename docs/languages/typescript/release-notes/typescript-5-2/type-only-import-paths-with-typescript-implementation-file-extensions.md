# `using` Declarations and Explicit Resource Management: Type-Only Import Paths with TypeScript Implementation File Extensions

TypeScript now allows both declaration *and* implementation file extensions to be included in type-only import paths, regardless of whether `allowImportingTsExtensions` is enabled.

This means that you can now write `import type` statements that use `.ts`, `.mts`, `.cts`, and `.tsx` file extensions.

```ts
import type { JustAType } from "./justTypes.ts";

export function f(param: JustAType) {
    // ...
}
```

It also means that `import()` types, which can be used in both TypeScript and JavaScript with JSDoc, can use those file extensions.

```js
/**
 * @param {import("./justTypes.ts").JustAType} param
 */
export function f(param) {
    // ...
}
```

For more information, [see the change here](https://github.com/microsoft/TypeScript/pull/54746).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.2.html. Licence: CC BY 4.0, code MIT.
