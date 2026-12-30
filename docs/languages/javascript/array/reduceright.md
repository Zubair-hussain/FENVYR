# Array.prototype.reduceRight()

The **`reduceRight()`** method of `Array` instances applies a function against an accumulator and each value of the array (from right-to-left) to reduce it to a single value.

See also `Array.prototype.reduce()` for left-to-right.

```js
const array = [
  [0, 1],
  [2, 3],
  [4, 5],
];

const result = array.reduceRight((accumulator, currentValue) =>
  accumulator.concat(currentValue),
);

console.log(result);
// Expected output: Array [4, 5, 2, 3, 0, 1]
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Array/reduceRight. Licence: CC BY-SA 2.5, code examples CC0.
