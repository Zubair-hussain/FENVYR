# ES6 Modules: namespace keyword

TypeScript used the `module` keyword to define both "internal modules" and "external modules";
this has been a bit of confusion for developers new to TypeScript.
"Internal modules" are closer to what most people would call a namespace; likewise, "external modules" in JS speak really just are modules now.

> Note: Previous syntax defining internal modules are still supported.

**Before**:

```ts
module Math {
    export function add(x, y) { ... }
}
```

**After**:

```ts
namespace Math {
    export function add(x, y) { ... }
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 1.5.html. Licence: CC BY 4.0, code MIT.
