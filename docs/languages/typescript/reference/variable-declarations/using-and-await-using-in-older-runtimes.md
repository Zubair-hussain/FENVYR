# Variable Declaration: using and await using in older runtimes

`using` and `await using` declarations can be used when targeting older ECMAScript editions as long as you are using
a compatible polyfill for `Symbol.dispose`/`Symbol.asyncDispose`, such as the one provided by default in recent
editions of NodeJS.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Variable Declarations.html. Licence: CC BY 4.0, code MIT.
