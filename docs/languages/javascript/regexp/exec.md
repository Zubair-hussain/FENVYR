# RegExp.prototype.exec()

The **`exec()`** method of `RegExp` instances executes a search with this regular expression for a match in a specified string and returns a result array, or [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null).

```js
const regex = /fo+/g;
const str = "table football, foosball";
let array;

while ((array = regex.exec(str)) !== null) {
  console.log(`Found ${array[0]}. Next starts at ${regex.lastIndex}.`);
  // Expected output: "Found foo. Next starts at 9."
  // Expected output: "Found foo. Next starts at 19."
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/RegExp/exec. Licence: CC BY-SA 2.5, code examples CC0.
