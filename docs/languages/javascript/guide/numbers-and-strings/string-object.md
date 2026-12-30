# Numbers and strings: String object

You can call methods directly on a string value:

```js
console.log("hello".toUpperCase()); // HELLO
```

The following methods are available on `String` values:

- Query: get the character or character code at a particular string index. Methods include `at()`, `charAt()`, `charCodeAt()`, and `codePointAt()`.
- Search: get information about a substring that conforms to a pattern, or test if a particular substring exists. Methods include `indexOf()`, `lastIndexOf()`, `startsWith()`, `endsWith()`, `includes()`, `match()`, `matchAll()`, and `search()`
- Composition: combine strings into a longer string. Methods include `padStart()`, `padEnd()`, `concat()`, and `repeat()`.
- Decomposition: break a string into smaller strings. Methods include `split()`, `slice()`, `substring()`, `substr()`, `trim()`, `trimStart()`, and `trimEnd()`.
- Transformation: return a new string based on the current string's content. Methods include `toLowerCase()`, `toUpperCase()`, `toLocaleLowerCase()`, `toLocaleUpperCase()`, `normalize()`, and `toWellFormed()`.

When working with strings, there are two other objects that provide important functionality for string manipulation: `RegExp` and `Intl`. They are introduced in [regular expressions](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Regular_expressions) and [internationalization](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Internationalization) respectively.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Numbers_and_strings. Licence: CC BY-SA 2.5, code examples CC0.
