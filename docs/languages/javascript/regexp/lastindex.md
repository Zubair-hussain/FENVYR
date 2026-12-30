# RegExp: lastIndex

The **`lastIndex`** data property of a `RegExp` instance specifies the index at which to start the next match.

```js
const regex = /foo/g;
const str = "table football, foosball";

regex.test(str);

console.log(regex.lastIndex);
// Expected output: 9

regex.test(str);

console.log(regex.lastIndex);
// Expected output: 19
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/RegExp/lastIndex. Licence: CC BY-SA 2.5, code examples CC0.
