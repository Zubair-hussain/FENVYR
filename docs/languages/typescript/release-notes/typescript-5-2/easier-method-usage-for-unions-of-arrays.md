# `using` Declarations and Explicit Resource Management: Easier Method Usage for Unions of Arrays

In previous versions of TypeScript, calling a method on a union of arrays could end in pain.

```ts
declare let array: string[] | number[];

array.filter(x => !!x);
//    ~~~~~~ error!
// This expression is not callable.
//   Each member of the union type '...' has signatures,
//   but none of those signatures are compatible
//   with each other.
```

In this example, TypeScript would try to see if each version of `filter` is compatible across `string[]` and `number[]`.
Without a coherent strategy, TypeScript threw its hands in the air and said "I can't make it work".

In TypeScript 5.2, before giving up in these cases, unions of arrays are treated as a special case.
A new array type is constructed out of each member's element type, and then the method is invoked on that.

Taking the above example, `string[] | number[]` is transformed into `(string | number)[]` (or `Array<string | number>`), and `filter` is invoked on that type.
There is a slight caveat which is that `filter` will produce an `Array<string | number>` instead of a `string[] | number[]`;
but for a freshly produced value there is less risk of something "going wrong".

This means lots of methods like `filter`, `find`, `some`, `every`, and `reduce` should all be invokable on unions of arrays in cases where they were not previously.

You can [read up more details on the implementing pull request](https://github.com/microsoft/TypeScript/pull/53489).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.2.html. Licence: CC BY 4.0, code MIT.
