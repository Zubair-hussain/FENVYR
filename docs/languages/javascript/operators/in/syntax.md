# in: Syntax

```js
prop in object
#prop in object
```

### Parameters

- `prop`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 9 (relational operators) or above. Its value is coerced to a property key (a [string](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String#string_coercion) or symbol).
- `#prop`
  - : A [private element identifier](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes/Private_elements) declared in an enclosing class.
- `object`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 10 (bitwise shift) or above that evaluates to the object to check.

### Return value

A boolean indicating whether `object` has the specified property, either directly or through its prototype chain. The `#prop in object` form checks whether `object` itself has the specified private element.

### Exceptions

- `TypeError`
  - : Thrown if `object` is not an object (i.e., a primitive).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/in. Licence: CC BY-SA 2.5, code examples CC0.
