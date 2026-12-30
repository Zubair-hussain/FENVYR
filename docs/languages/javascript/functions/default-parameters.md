# Default parameters

**Default function parameters** allow named parameters to be initialized with default values if no value or `undefined` is passed.

```js
function multiply(a, b = 1) {
  return a * b;
}

console.log(multiply(5, 2));
// Expected output: 10

console.log(multiply(5));
// Expected output: 5
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Functions/Default_parameters. Licence: CC BY-SA 2.5, code examples CC0.
