# RegExp: Instance properties

These properties are defined on `RegExp.prototype` and shared by all `RegExp` instances.

- `RegExp.prototype.constructor`
  - : The constructor function that created the instance object. For `RegExp` instances, the initial value is the `RegExp` constructor.
- `RegExp.prototype.dotAll`
  - : Whether `.` matches newlines or not.
- `RegExp.prototype.flags`
  - : A string that contains the flags of the `RegExp` object.
- `RegExp.prototype.global`
  - : Whether to test the regular expression against all possible matches in a string, or only against the first.
- `RegExp.prototype.hasIndices`
  - : Whether the regular expression result exposes the start and end indices of captured substrings.
- `RegExp.prototype.ignoreCase`
  - : Whether to ignore case while attempting a match in a string.
- `RegExp.prototype.multiline`
  - : Whether or not to search in strings across multiple lines.
- `RegExp.prototype.source`
  - : The text of the pattern.
- `RegExp.prototype.sticky`
  - : Whether or not the search is sticky.
- `RegExp.prototype.unicode`
  - : Whether or not Unicode features are enabled.
- `RegExp.prototype.unicodeSets`
  - : Whether or not the `v` flag, an upgrade to the `u` mode, is enabled.

These properties are own properties of each `RegExp` instance.

- `lastIndex`
  - : The index at which to start the next match.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/RegExp. Licence: CC BY-SA 2.5, code examples CC0.
