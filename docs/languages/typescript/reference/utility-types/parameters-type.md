# Utility Types: Parameters<Type>

<blockquote class=bg-reading>

Released:
[3.1](https://github.com/microsoft/TypeScript/pull/26243)

</blockquote>

Constructs a tuple type from the types used in the parameters of a function type `Type`.

For overloaded functions, this will be the parameters of the _last_ signature; see [Inferring Within Conditional Types](/docs/handbook/2/conditional-types.html#inferring-within-conditional-types).

### Example

```ts
// @errors: 2344
declare function f1(arg: { a: number; b: string }): void;

type T0 = Parameters<() => string>;
//    ^?
type T1 = Parameters<(s: string) => void>;
//    ^?
type T2 = Parameters<<T>(arg: T) => T>;
//    ^?
type T3 = Parameters<typeof f1>;
//    ^?
type T4 = Parameters<any>;
//    ^?
type T5 = Parameters<never>;
//    ^?
type T6 = Parameters<string>;
//    ^?
type T7 = Parameters<Function>;
//    ^?
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Utility Types.html. Licence: CC BY 4.0, code MIT.
