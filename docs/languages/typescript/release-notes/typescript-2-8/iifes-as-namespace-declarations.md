# Conditional Types: IIFEs as namespace declarations

An IIFE returning a function, class or empty object literal, is also recognized as a namespace:

```js
var C = (function() {
  function C(n) {
    this.p = n;
  }
  return C;
})();
C.staticProperty = 1;
```

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 2.8.html. Licence: CC BY 4.0, code MIT.
