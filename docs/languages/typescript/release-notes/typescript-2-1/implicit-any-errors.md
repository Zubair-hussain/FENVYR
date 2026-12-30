# `keyof` and Lookup Types: Implicit any errors

One great benefit of this is that you'll see _way fewer_ implicit `any` errors when running with [`noImplicitAny`](/tsconfig#noImplicitAny).
Implicit `any` errors are only reported when the compiler is unable to know the type of a variable without a type annotation.

##### Example

```ts
function f3() {
  let x = []; // Error: Variable 'x' implicitly has type 'any[]' in some locations where its type cannot be determined.
  x.push(5);
  function g() {
    x; // Error: Variable 'x' implicitly has an 'any[]' type.
  }
}
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 2.1.html. Licence: CC BY 4.0, code MIT.
