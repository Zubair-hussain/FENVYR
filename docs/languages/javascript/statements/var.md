# var

The **`var`** statement declares function-scoped or globally-scoped variables, optionally initializing each to a value.

```js
var x = 1;

if (x === 1) {
  var x = 2;

  console.log(x);
  // Expected output: 2
}

console.log(x);
// Expected output: 2
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Statements/var. Licence: CC BY-SA 2.5, code examples CC0.
