# Strict function types: Suppress errors in .ts files using '// @ts-ignore' comments

TypeScript 2.6 supports suppressing errors in .ts files using `// @ts-ignore` comments placed above the offending lines.

##### Example

```ts
if (false) {
  // @ts-ignore: Unreachable code error
  console.log("hello");
}
```

A `// @ts-ignore` comment suppresses all errors that originate on the following line.
It is recommended practice to have the remainder of the comment following `@ts-ignore` explain which error is being suppressed.

Please note that this comment only suppresses the error reporting, and we recommend you use this comments _very sparingly_.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 2.6.html. Licence: CC BY 4.0, code MIT.
