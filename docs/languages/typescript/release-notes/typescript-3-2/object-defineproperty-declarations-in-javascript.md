# `strictBindCallApply`: Object.defineProperty declarations in JavaScript

When writing in JavaScript files (using [`allowJs`](/tsconfig#allowJs)), TypeScript now recognizes declarations that use `Object.defineProperty`.
This means you'll get better completions, and stronger type-checking when enabling type-checking in JavaScript files (by turning on the [`checkJs`](/tsconfig#checkJs) option or adding a `// @ts-check` comment to the top of your file).

```js
// @ts-check

let obj = {};
Object.defineProperty(obj, "x", { value: "hello", writable: false });

obj.x.toLowercase();
//    ~~~~~~~~~~~
//    error:
//     Property 'toLowercase' does not exist on type 'string'.
//     Did you mean 'toLowerCase'?

obj.x = "world";
//  ~
//  error:
//   Cannot assign to 'x' because it is a read-only property.
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 3.2.html. Licence: CC BY 4.0, code MIT.
