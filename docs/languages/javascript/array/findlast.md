# Array.prototype.findLast()

The **`findLast()`** method of `Array` instances iterates the array in reverse order and returns the value of the first element that satisfies the provided testing function.
If no elements satisfy the testing function, `undefined` is returned.

If you need to find:

- the _first_ element that matches, use `find()`.
- the _index_ of the last matching element in the array, use `findLastIndex()`.
- the _index of a value_, use `indexOf()`.
  (It's similar to `findIndex()`, but checks each element for equality with the value instead of using a testing function.)
- whether a value _exists_ in an array, use `includes()`.
  Again, it checks each element for equality with the value instead of using a testing function.
- if any element satisfies the provided testing function, use `some()`.

```js
const array = [5, 12, 50, 130, 44];

const found = array.findLast((element) => element > 45);

console.log(found);
// Expected output: 130
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Array/findLast. Licence: CC BY-SA 2.5, code examples CC0.
