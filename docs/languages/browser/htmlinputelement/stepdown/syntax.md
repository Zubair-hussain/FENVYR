# HTMLInputElement: stepDown() method: Syntax

```js
stepDown()
stepDown(stepDecrement)
```

### Parameters

- `stepDecrement` (optional)
  - : A numeric value. If no parameter is passed, _stepDecrement_ defaults to 1.

    If the value is a float, the value will decrement as if
    [`Math.floor(stepDecrement)`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Math/floor)
    was passed. If the value is negative, the value will be incremented instead of
    decremented.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLInputElement/stepDown. Licence: CC BY-SA 2.5, code examples CC0.
