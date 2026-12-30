# Control Flow Analysis of Aliased Conditions and Discriminants: Exact Optional Property Types (--exactOptionalPropertyTypes)

In JavaScript, reading a _missing_ property on an object produces the value `undefined`.
It's also possible to _have_ an actual property with the value `undefined`.
A lot of code in JavaScript tends to treat these situations the same way, and so initially TypeScript just interpreted every optional property as if a user had written `undefined` in the type.
For example,

```ts
interface Person {
  name: string;
  age?: number;
}
```

was considered equivalent to

```ts
interface Person {
  name: string;
  age?: number | undefined;
}
```

What this meant is that a user could explicitly write `undefined` in place of `age`.

```ts
const p: Person = {
  name: "Daniel",
  age: undefined, // This is okay by default.
};
```

So by default, TypeScript doesn't distinguish between a present property with the value `undefined` and a missing property.
While this works most of the time, not all code in JavaScript makes the same assumptions.
Functions and operators like `Object.assign`, `Object.keys`, object spread (`{ ...obj }`), and `for`-`in` loops behave differently depending on whether or not a property actually exists on an object.
In the case of our `Person` example, this could potentially lead to runtime errors if the `age` property was observed in a context where its presence was important.

In TypeScript 4.4, the new flag [`exactOptionalPropertyTypes`](/tsconfig#exactOptionalPropertyTypes) specifies that optional property types should be interpreted exactly as written, meaning that `| undefined` is not added to the type:

```ts
// @exactOptionalPropertyTypes
// @errors: 2322 2375
interface Person {
  name: string;
  age?: number;
}
// ---cut---
// With 'exactOptionalPropertyTypes' on:
const p: Person = {
  name: "Daniel",
  age: undefined, // Error! undefined isn't a number
};
```

This flag is **not** part of the [`strict`](/tsconfig#strict) family and needs to be turned on explicitly if you'd like this behavior.
It also requires [`strictNullChecks`](/tsconfig#strictNullChecks) to be enabled as well.
We've been making updates to DefinitelyTyped and other definitions to try to make the transition as straightforward as possible, but you may encounter some friction with this depending on how your code is structured.

For more information, you can [take a look at the implementing pull request here](https://github.com/microsoft/TypeScript/pull/43947).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.4.html. Licence: CC BY 4.0, code MIT.
