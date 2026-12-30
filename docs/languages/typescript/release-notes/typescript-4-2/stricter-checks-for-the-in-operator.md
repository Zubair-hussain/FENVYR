# Smarter Type Alias Preservation: Stricter Checks For The in Operator

In JavaScript, it is a runtime error to use a non-object type on the right side of the `in` operator.
TypeScript 4.2 ensures this can be caught at design-time.

```ts
// @errors: 2361 2322
"foo" in 42;
```

This check is fairly conservative for the most part, so if you have received an error about this, it is likely an issue in the code.

A big thanks to our external contributor [Jonas Hübotter](https://github.com/jonhue) for [their pull request](https://github.com/microsoft/TypeScript/pull/41928)!

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.2.html. Licence: CC BY 4.0, code MIT.
