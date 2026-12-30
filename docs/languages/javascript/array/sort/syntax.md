# Array.prototype.sort(): Syntax

```js
sort()
sort(compareFn)
```

### Parameters

- `compareFn` (optional)
  - : A function that determines the order of the elements. The function is called with the following arguments:
    - `a`
      - : The first element for comparison. Will never be `undefined`.
    - `b`
      - : The second element for comparison. Will never be `undefined`.

    It should return a number where:
    - A negative value indicates that `a` should come before `b`.
    - A positive value indicates that `a` should come after `b`.
    - Zero or `NaN` indicates that `a` and `b` are considered equal.

    To memorize this, remember that `(a, b) => a - b` sorts numbers in ascending order.

    If omitted, the array elements are converted to strings, then sorted according to each character's Unicode code point value.

### Return value

The reference to the original array, now sorted. Note that the array is sorted _[in place](https://en.wikipedia.org/wiki/In-place_algorithm)_, and no copy is made.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Array/sort. Licence: CC BY-SA 2.5, code examples CC0.
