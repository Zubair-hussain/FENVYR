# Improved Intersection Reduction, Union Compatibility, and Narrowing: Improved Inference for infer Types in Template String Types

TypeScript recently introduced a way to add `extends` constraints to `infer` type variables in conditional types.

```ts
// Grabs the first element of a tuple if it's assignable to 'number',
// and returns 'never' if it can't find one.
type TryGetNumberIfFirst<T> =
    T extends [infer U extends number, ...unknown[]] ? U : never;
```

If these `infer` types appear in a template string type and are constrained to a primitive type, TypeScript will now try to parse out a literal type.

```ts
// SomeNum used to be 'number'; now it's '100'.
type SomeNum = "100" extends `${infer U extends number}` ? U : never;

// SomeBigInt used to be 'bigint'; now it's '100n'.
type SomeBigInt = "100" extends `${infer U extends bigint}` ? U : never;

// SomeBool used to be 'boolean'; now it's 'true'.
type SomeBool = "true" extends `${infer U extends boolean}` ? U : never;
```

This can now better convey what a library will do at runtime, and give more precise types.

One note on this is that when TypeScript parses these literal types out it will greedily try to parse out as much of what looks like of the appropriate primitive type;
however it then checks to see if the print-back of that primitive matches up with the string contents.
In other words, TypeScript checks whether the going from the string, to the primitive, and back matches.
If it doesn't see that the string can be "round-tripped", then it will fall back to the base primitive type.

```ts
// JustNumber is `number` here because TypeScript parses out `"1.0"`, but `String(Number("1.0"))` is `"1"` and doesn't match.
type JustNumber = "1.0" extends `${infer T extends number}` ? T : never;
```

You can [see more about this feature here](https://github.com/microsoft/TypeScript/pull/48094).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.8.html. Licence: CC BY 4.0, code MIT.
