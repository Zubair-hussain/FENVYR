# Import Attributes: Stable Support resolution-mode in Import Types

In TypeScript 4.7, TypeScript added support for a `resolution-mode` attribute in `/// <reference types="..." />` to control whether a specifier should be resolved via `import` or `require` semantics.

```ts
/// <reference types="pkg" resolution-mode="require" />

// or

/// <reference types="pkg" resolution-mode="import" />
```

A corresponding field was added to import assertions on type-only imports as well;
however, it was only supported in nightly versions of TypeScript.
The rationale was that in spirit, import *assertions* were not intended to guide module resolution.
So this feature was shipped experimentally in a nightly-only mode to get more feedback.

But given that *[import attributes](#import-attributes)* can guide resolution, and that we've seen reasonable use-cases, TypeScript 5.3 now supports the `resolution-mode` attribute for `import type`.

```ts
// Resolve `pkg` as if we were importing with a `require()`
import type { TypeFromRequire } from "pkg" with {
    "resolution-mode": "require"
};

// Resolve `pkg` as if we were importing with an `import`
import type { TypeFromImport } from "pkg" with {
    "resolution-mode": "import"
};

export interface MergedType extends TypeFromRequire, TypeFromImport {}
```

These import attributes can also be used on `import()` types.

```ts
export type TypeFromRequire =
    import("pkg", { with: { "resolution-mode": "require" } }).TypeFromRequire;

export type TypeFromImport =
    import("pkg", { with: { "resolution-mode": "import" } }).TypeFromImport;

export interface MergedType extends TypeFromRequire, TypeFromImport {}
```

For more information, [check out the change here](https://github.com/microsoft/TypeScript/pull/55725)

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.3.html. Licence: CC BY 4.0, code MIT.
