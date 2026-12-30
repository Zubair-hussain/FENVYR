# Array.from(): Syntax

```js
Array.from(items)
Array.from(items, mapFn)
Array.from(items, mapFn, thisArg)
```

### Parameters

- `items`
  - : An iterable or array-like object to convert to an array.
- `mapFn` (optional)
  - : A function to call on every element of the array. If provided, every value to be added to the array is first passed through this function, and `mapFn`'s return value is added to the array instead. The function is called with the following arguments:
    - `element`
      - : The current element being processed in the array.
    - `index`
      - : The index of the current element being processed in the array.
- `thisArg` (optional)
  - : Value to use as `this` when executing `mapFn`.

### Return value

A new `Array` instance.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Array/from. Licence: CC BY-SA 2.5, code examples CC0.
