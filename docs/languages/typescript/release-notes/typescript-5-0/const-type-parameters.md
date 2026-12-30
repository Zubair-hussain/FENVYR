# Decorators: const Type Parameters

When inferring the type of an object, TypeScript will usually choose a type that's meant to be general.
For example, in this case, the inferred type of `names` is `string[]`:

```ts
type HasNames = { names: readonly string[] };
function getNamesExactly<T extends HasNames>(arg: T): T["names"] {
    return arg.names;
}

// Inferred type: string[]
const names = getNamesExactly({ names: ["Alice", "Bob", "Eve"]});
```

Usually the intent of this is to enable mutation down the line.

However, depending on what exactly `getNamesExactly` does and how it's intended to be used, it can often be the case that a more-specific type is desired.

Up until now, API authors have typically had to recommend adding `as const` in certain places to achieve the desired inference:

```ts
// The type we wanted:
//    readonly ["Alice", "Bob", "Eve"]
// The type we got:
//    string[]
const names1 = getNamesExactly({ names: ["Alice", "Bob", "Eve"]});

// Correctly gets what we wanted:
//    readonly ["Alice", "Bob", "Eve"]
const names2 = getNamesExactly({ names: ["Alice", "Bob", "Eve"]} as const);
```

This can be cumbersome and easy to forget.
In TypeScript 5.0, you can now add a `const` modifier to a type parameter declaration to cause `const`-like inference to be the default:

```ts
type HasNames = { names: readonly string[] };
function getNamesExactly<const T extends HasNames>(arg: T): T["names"] {
//                       ^^^^^
    return arg.names;
}

// Inferred type: readonly ["Alice", "Bob", "Eve"]
// Note: Didn't need to write 'as const' here
const names = getNamesExactly({ names: ["Alice", "Bob", "Eve"] });
```

Note that the `const` modifier doesn't *reject* mutable values, and doesn't require immutable constraints.
Using a mutable type constraint might give surprising results.
For example:

```ts
declare function fnBad<const T extends string[]>(args: T): void;

// 'T' is still 'string[]' since 'readonly ["a", "b", "c"]' is not assignable to 'string[]'
fnBad(["a", "b" ,"c"]);
```

Here, the inferred candidate for `T` is `readonly ["a", "b", "c"]`, and a `readonly` array can't be used where a mutable one is needed.
In this case, inference falls back to the constraint, the array is treated as `string[]`, and the call still proceeds successfully.

A better definition of this function should use `readonly string[]`:

```ts
declare function fnGood<const T extends readonly string[]>(args: T): void;

// T is readonly ["a", "b", "c"]
fnGood(["a", "b" ,"c"]);
```

Similarly, remember to keep in mind that the `const` modifier only affects inference of object, array and primitive expressions that were written within the call, so arguments which wouldn't (or couldn't) be modified with `as const` won't see any change in behavior:

```ts
declare function fnGood<const T extends readonly string[]>(args: T): void;
const arr = ["a", "b" ,"c"];

// 'T' is still 'string[]'-- the 'const' modifier has no effect here
fnGood(arr);
```

[See the pull request](https://github.com/microsoft/TypeScript/pull/51865) and the ([first](https://github.com/microsoft/TypeScript/issues/30680) and [second](https://github.com/microsoft/TypeScript/issues/41114)) motivating issues for more details.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.0.html. Licence: CC BY 4.0, code MIT.
