# Array.prototype.some()

The **`some()`** method of `Array` instances returns `true` if it finds an element in the array that satisfies the provided testing function. Otherwise, it returns `false`.

```js
const array = [1, 2, 3, 4, 5];

// Checks whether an element is even
const even = (element) => element % 2 === 0;

console.log(array.some(even));
// Expected output: true
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Array/some. Licence: CC BY-SA 2.5, code examples CC0.
