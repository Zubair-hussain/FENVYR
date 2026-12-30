# RegExp.prototype.sticky

The **`sticky`** accessor property of `RegExp` instances returns whether or not the `y` flag is used with this regular expression.

```js
const str = "table football";
const regex = /foo/y;

regex.lastIndex = 6;

console.log(regex.sticky);
// Expected output: true

console.log(regex.test(str));
// Expected output: true

console.log(regex.test(str));
// Expected output: false
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/RegExp/sticky. Licence: CC BY-SA 2.5, code examples CC0.
