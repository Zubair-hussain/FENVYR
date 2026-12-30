# Granular Checks for Branches in Return Expressions

Consider some code like the following:

```ts
declare const untypedCache: Map<any, any>;

function getUrlObject(urlString: string): URL {
    return untypedCache.has(urlString) ?
        untypedCache.get(urlString) :
        urlString;
}
```

The intent of this code is to retrieve a URL object from a cache if it exists, or to create a new URL object if it doesn't.
However, there's a bug: we forgot to actually construct a new URL object with the input.
Unfortunately, TypeScript generally didn't catch this sort of bug.

When TypeScript checks conditional expressions like `cond ? trueBranch : falseBranch`, its type is treated as a union of the types of the two branches.
In other words, it gets the type of `trueBranch` and `falseBranch`, and combines them into a union type.
In this case, the type of `untypedCache.get(urlString)` is `any`, and the type of `urlString` is `string`.
This is where things go wrong because `any` is so infectious in how it interacts with other types.
The union `any | string` is simplified to `any`, so by the time TypeScript starts checking whether the expression in our `return` statement is compatible with the expected return type of `URL`, the type system has lost any information that would have caught the bug in this code.

In TypeScript 5.8, the type system special-cases conditional expressions directly inside `return` statements.
Each branch of the conditional is checked against the declared return type of the containing functions (if one exists), so the type system can catch the bug in the example above.

```ts
declare const untypedCache: Map<any, any>;

function getUrlObject(urlString: string): URL {
    return untypedCache.has(urlString) ?
        untypedCache.get(urlString) :
        urlString;
    //  ~~~~~~~~~
    // error! Type 'string' is not assignable to type 'URL'.
}
```

This change was made [within this pull request](https://github.com/microsoft/TypeScript/pull/56941), as part of a broader set of future improvements for TypeScript.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.8.html. Licence: CC BY 4.0, code MIT.
