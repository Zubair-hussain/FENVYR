# Object.prototype.toString()

The **`toString()`** method of `Object` instances returns a string representing this object. This method is meant to be overridden by derived objects for custom [type coercion](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Data_structures#type_coercion) logic.

```js
const map = new Map();

console.log(map.toString());
// Expected output: "[object Map]"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Object/toString. Licence: CC BY-SA 2.5, code examples CC0.
