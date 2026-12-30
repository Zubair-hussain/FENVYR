# Util: util.stripVTControlCharacters(str)

* `str` {string}
* Returns: {string}

Returns `str` with any ANSI escape codes removed.

```js
console.log(util.stripVTControlCharacters('\u001B[4mvalue\u001B[0m'));
// Prints "value"
```

---
Source: Node.js documentation, https://nodejs.org/api/util.html. Licence: MIT.
