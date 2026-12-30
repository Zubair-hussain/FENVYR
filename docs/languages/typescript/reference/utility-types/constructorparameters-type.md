# Utility Types: ConstructorParameters<Type>

<blockquote class=bg-reading>

Released:
[3.1](https://github.com/microsoft/TypeScript/pull/26243)

</blockquote>

Constructs a tuple or array type from the types of a constructor function type. It produces a tuple type with all the parameter types (or the type `never` if `Type` is not a function).

### Example

```ts
// @errors: 2344
// @strict: false
type T0 = ConstructorParameters<ErrorConstructor>;
//    ^?
type T1 = ConstructorParameters<FunctionConstructor>;
//    ^?
type T2 = ConstructorParameters<RegExpConstructor>;
//    ^?
class C {
  constructor(a: number, b: string) {}
}
type T3 = ConstructorParameters<typeof C>;
//    ^?
type T4 = ConstructorParameters<any>;
//    ^?

type T5 = ConstructorParameters<Function>;
//    ^?
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Utility Types.html. Licence: CC BY 4.0, code MIT.
