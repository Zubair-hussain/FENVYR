# Disallowed Nullish and Truthy Checks: Support for Arbitrary Module Identifiers

JavaScript allows modules to export bindings with invalid identifier names as string literals:

```ts
const banana = "🍌";

export { banana as "🍌" };
```

Likewise, it allows modules to grab imports with these arbitrary names and bind them to valid identifiers:

```ts
import { "🍌" as banana } from "./foo"

/**
 * om nom nom
 */
function eat(food: string) {
    console.log("Eating", food);
};

eat(banana);
```

This seems like a cute party trick (if you're as fun as we are at parties), but it has its uses for interoperability with other languages (typically via JavaScript/WebAssembly boundaries), since other languages may have different rules for what constitutes a valid identifier.
It can also be useful for tools that generate code, like esbuild [with its `inject` feature](https://esbuild.github.io/api/#inject).

TypeScript 5.6 now allows you to use these arbitrary module identifiers in your code!
We'd like to thank [Evan Wallace](https://github.com/evanw) who [contributed this change to TypeScript](https://github.com/microsoft/TypeScript/pull/58640)!

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.6.html. Licence: CC BY 4.0, code MIT.
