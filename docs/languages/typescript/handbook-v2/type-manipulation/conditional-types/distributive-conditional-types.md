# Conditional Types: Distributive Conditional Types

When conditional types act on a generic type, they become _distributive_ when given a union type.
For example, take the following:

```ts
type ToArray<Type> = Type extends any ? Type[] : never;
```

If we plug a union type into `ToArray`, then the conditional type will be applied to each member of that union.

```ts
type ToArray<Type> = Type extends any ? Type[] : never;

type StrArrOrNumArr = ToArray<string | number>;
//   ^?
```

What happens here is that `ToArray` distributes on:

```ts
type StrArrOrNumArr =
  // ---cut---
  string | number;
```

and maps over each member type of the union, to what is effectively:

```ts
type ToArray<Type> = Type extends any ? Type[] : never;
type StrArrOrNumArr =
  // ---cut---
  ToArray<string> | ToArray<number>;
```

which leaves us with:

```ts
type StrArrOrNumArr =
  // ---cut---
  string[] | number[];
```

Typically, distributivity is the desired behavior.
To avoid that behavior, you can surround each side of the `extends` keyword with square brackets.

```ts
type ToArrayNonDist<Type> = [Type] extends [any] ? Type[] : never;

// 'ArrOfStrOrNum' is no longer a union.
type ArrOfStrOrNum = ToArrayNonDist<string | number>;
//   ^?
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/handbook-v2/Type Manipulation/Conditional Types.html. Licence: CC BY 4.0, code MIT.
