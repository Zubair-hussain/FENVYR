# Separate Write Types on Properties: ConstructorParameters Works on Abstract Classes

In TypeScript 4.3, the `ConstructorParameters` type helper now works on `abstract` classes.

```ts
abstract class C {
  constructor(a: string, b: number) {
    // ...
  }
}

// Has the type '[a: string, b: number]'.
type CParams = ConstructorParameters<typeof C>;
```

This is thanks to work done in TypeScript 4.2, where construct signatures can be marked as abstract:

```ts
type MyConstructorOf<T> = {
    abstract new(...args: any[]): T;
}

// or using the shorthand syntax:

type MyConstructorOf<T> = abstract new (...args: any[]) => T;
```

You can [see the change in more detail on GitHub](https://github.com/microsoft/TypeScript/pull/43380).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 4.3.html. Licence: CC BY 4.0, code MIT.
