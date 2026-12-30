# RegExp: Instance methods

- `RegExp.prototype.compile()` (deprecated)
  - : (Re-)compiles a regular expression during execution of a script.
- `RegExp.prototype.exec()`
  - : Executes a search for a match in its string parameter.
- `RegExp.prototype.test()`
  - : Tests for a match in its string parameter.
- `RegExp.prototype.toString()`
  - : Returns a string representing the specified object. Overrides the `Object.prototype.toString()` method.
- [`RegExp.prototype[Symbol.match]()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/RegExp/Symbol.match)
  - : Performs match to given string and returns match result.
- [`RegExp.prototype[Symbol.matchAll]()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/RegExp/Symbol.matchAll)
  - : Returns all matches of the regular expression against a string.
- [`RegExp.prototype[Symbol.replace]()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/RegExp/Symbol.replace)
  - : Replaces matches in given string with new substring.
- [`RegExp.prototype[Symbol.search]()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/RegExp/Symbol.search)
  - : Searches the match in given string and returns the index the pattern found in the string.
- [`RegExp.prototype[Symbol.split]()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/RegExp/Symbol.split)
  - : Splits given string into an array by separating the string into substrings.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/RegExp. Licence: CC BY-SA 2.5, code examples CC0.
