# `strictBindCallApply`

TypeScript 3.2 introduces a new [`strictBindCallApply`](/tsconfig#strictBindCallApply) compiler option (in the [`strict`](/tsconfig#strict) family of options) with which the `bind`, `call`, and `apply` methods on function objects are strongly typed and strictly checked.

```ts
function foo(a: number, b: string): string {
  return a + b;
}

let a = foo.apply(undefined, [10]); // error: too few arguments
let b = foo.apply(undefined, [10, 20]); // error: 2nd argument is a number
let c = foo.apply(undefined, [10, "hello", 30]); // error: too many arguments
let d = foo.apply(undefined, [10, "hello"]); // okay! returns a string
```

This is achieved by introducing two new types, `CallableFunction` and `NewableFunction`, in `lib.d.ts`. These types contain specialized generic method declarations for `bind`, `call`, and `apply` for regular functions and constructor functions, respectively. The declarations use generic rest parameters (see #24897) to capture and reflect parameter lists in a strongly typed manner. In [`strictBindCallApply`](/tsconfig#strictBindCallApply) mode these declarations are used in place of the (very permissive) declarations provided by type `Function`.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 3.2.html. Licence: CC BY 4.0, code MIT.
