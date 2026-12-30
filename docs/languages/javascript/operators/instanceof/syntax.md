# instanceof: Syntax

```js
object instanceof constructor
```

### Parameters

- `object`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 9 (relational operators) or above whose value is tested.
- `constructor`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 10 (bitwise shift) or above that evaluates to the constructor to test against or an object with a [`[Symbol.hasInstance]()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/hasInstance) method.

### Return value

A boolean indicating whether `constructor` considers `object` to be an instance. For an ordinary constructor with the default behavior, this checks whether `constructor.prototype` appears in the prototype chain of `object`.

### Exceptions

- `TypeError`
  - : Thrown if `constructor` is not an object. If `constructor` doesn't have a [`[Symbol.hasInstance]()`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Symbol/hasInstance) method, it must also be a function.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/instanceof. Licence: CC BY-SA 2.5, code examples CC0.
