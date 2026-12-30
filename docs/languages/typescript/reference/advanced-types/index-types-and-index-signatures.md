# Advanced Types: Index types and index signatures

`keyof` and `T[K]` interact with index signatures. An index signature parameter type must be 'string' or 'number'.
If you have a type with a string index signature, `keyof T` will be `string | number`
(and not just `string`, since in JavaScript you can access an object property either
by using strings (`object["42"]`) or numbers (`object[42]`)).
And `T[string]` is just the type of the index signature:

```ts
interface Dictionary<T> {
  [key: string]: T;
}
let keys: keyof Dictionary<number>;
//     ^?
let value: Dictionary<number>["foo"];
//      ^?
```

If you have a type with a number index signature, `keyof T` will just be `number`.

```ts
// @errors: 2339
interface Dictionary<T> {
  [key: number]: T;
}

let keys: keyof Dictionary<number>;
//     ^?
let numberValue: Dictionary<number>[42];
//     ^?
let value: Dictionary<number>["foo"];
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Advanced Types.html. Licence: CC BY 4.0, code MIT.
