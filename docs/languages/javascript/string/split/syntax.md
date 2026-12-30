# String.prototype.split(): Syntax

```js
split(separator)
split(separator, limit)
```

### Parameters

- `separator`
  - : The pattern describing where each split should occur. Can be `undefined`, a string, or an object with a [`Symbol.split`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/split) method — the typical example being a `regular expression`. Omitting `separator` or passing `undefined` causes `split()` to return an array with the calling string as a single element. All values that are not `undefined` or objects with a `[Symbol.split]()` method are [coerced to strings](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String#string_coercion).
- `limit` (optional)
  - : A non-negative integer specifying a limit on the number of substrings to be included in the array. If provided, splits the string at each occurrence of the specified `separator`, but stops when `limit` entries have been placed in the array. Any leftover text is not included in the array at all.
    - The array may contain fewer entries than `limit` if the end of the string is reached before the limit is reached.
    - If `limit` is `0`, `[]` is returned.

### Return value

If `separator` is a string, an `Array` of strings is returned, split at each point where the `separator` occurs in the given string.

If `separator` is a regex, the returned `Array` also contains the [captured groups](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Regular_expressions/Capturing_group) for each separator match; see below for details. The capturing groups may be unmatched, in which case they are `undefined` in the array.

If `separator` has a custom `[Symbol.split]()` method, its return value is directly returned.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/String/split. Licence: CC BY-SA 2.5, code examples CC0.
