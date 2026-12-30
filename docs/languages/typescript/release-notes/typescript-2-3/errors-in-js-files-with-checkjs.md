# Generators and Iteration for ES5/ES3: Errors in .js files with --checkJs

By default the TypeScript compiler does not report any errors in .js files including using [`allowJs`](/tsconfig#allowJs).
With TypeScript 2.3 type-checking errors can also be reported in `.js` files with [`checkJs`](/tsconfig#checkJs).

You can skip checking some files by adding `// @ts-nocheck` comment to them; conversely you can choose to check only a few `.js` files by adding `// @ts-check` comment to them without setting [`checkJs`](/tsconfig#checkJs).
You can also ignore errors on specific lines by adding `// @ts-ignore` on the preceding line.

`.js` files are still checked to ensure that they only include standard ECMAScript features; type annotations are only allowed in `.ts` files and are flagged as errors in `.js` files.
JSDoc comments can be used to add some type information to your JavaScript code, see [JSDoc Support documentation](https://github.com/Microsoft/TypeScript/wiki/JSDoc-support-in-JavaScript) for more details about the supported JSDoc constructs.

See [Type checking JavaScript Files documentation](https://github.com/Microsoft/TypeScript/wiki/Type-Checking-JavaScript-Files) for more details.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 2.3.html. Licence: CC BY 4.0, code MIT.
