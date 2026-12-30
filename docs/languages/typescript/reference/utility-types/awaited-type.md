# Utility Types: Awaited<Type>

<blockquote class=bg-reading>

Released:
[4.5](/docs/handbook/release-notes/typescript-4-5.html#the-awaited-type-and-promise-improvements)

</blockquote>

This type is meant to model operations like `await` in `async` functions, or the
`.then()` method on `Promise`s - specifically, the way that they recursively
unwrap `Promise`s.

### Example

```ts
type A = Awaited<Promise<string>>;
//   ^?

type B = Awaited<Promise<Promise<number>>>;
//   ^?

type C = Awaited<boolean | Promise<number>>;
//   ^?
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Utility Types.html. Licence: CC BY 4.0, code MIT.
