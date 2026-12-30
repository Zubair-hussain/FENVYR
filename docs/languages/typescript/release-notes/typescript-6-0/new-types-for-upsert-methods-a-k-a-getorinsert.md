# Less Context-Sensitivity on `this`-less Functions: New Types for "upsert" Methods (a.k.a. getOrInsert)

A common pattern with `Map`s is to check if a key exists, and if not, set and fetch a default value.

```ts
function processOptions(compilerOptions: Map<string, unknown>) {
    let strictValue: unknown;
    if (compilerOptions.has("strict")) {
        strictValue = compilerOptions.get("strict");
    }
    else {
        strictValue = true;
        compilerOptions.set("strict", strictValue);
    }
    // ...
}
```

This pattern can be tedious.
[ECMAScript's "upsert" proposal](https://github.com/tc39/proposal-upsert) recently reached stage 4, and introduces 2 new methods on `Map` and `WeakMap`:

- `getOrInsert`
- `getOrInsertComputed`

These methods have been added to the `esnext` lib so that you can start using them immediately in TypeScript 6.0.

With `getOrInsert`, we can replace our code above with the following:

```ts
function processOptions(compilerOptions: Map<string, unknown>) {
    let strictValue = compilerOptions.getOrInsert("strict", true);
    // ...
}
```

`getOrInsertComputed` works similarly, but is for cases where the default value may be expensive to compute (e.g. requires lots of computations, allocations, or does long-running synchronous I/O).
Instead, it takes a callback that will only be called if the key is not already present.

```ts
someMap.getOrInsertComputed("someKey", () => {
    return computeSomeExpensiveValue(/*...*/);
});
```

This callback is also given the key as an argument, which can be useful for cases where the default value is based on the key.

```ts
someMap.getOrInsertComputed(someKey, computeSomeExpensiveDefaultValue);

function computeSomeExpensiveValue(key: string) {
    // ...
}
```

[This update](https://github.com/microsoft/TypeScript/pull/62612) was contributed thanks to GitHub user [Renegade334](https://github.com/Renegade334).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 6.0.html. Licence: CC BY 4.0, code MIT.
