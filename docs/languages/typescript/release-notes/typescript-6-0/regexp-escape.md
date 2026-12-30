# Less Context-Sensitivity on `this`-less Functions: RegExp.escape

When constructing some literal string to match within a regular expression, it is important to escape special regular expression characters like `*`, `+`, `?`, `(`, `)`, etc.
The [RegExp Escaping ECMAScript proposal](https://github.com/tc39/proposal-regex-escaping) has reached stage 4, and introduces a new `RegExp.escape` function that takes care of this for you.

```ts
function matchWholeWord(word: string, text: string) {
    const escapedWord = RegExp.escape(word);
    const regex = new RegExp(`\\b${escapedWord}\\b`, "g");
    return text.match(regex);
}
```

`RegExp.escape` is available in the `es2025` lib, so you can start using it in TypeScript 6.0 today.

[This work](https://github.com/microsoft/TypeScript/pull/63046) was contributed thanks [Kenta Moriuchi](https://github.com/petamoriken).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 6.0.html. Licence: CC BY 4.0, code MIT.
