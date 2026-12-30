# Spread syntax (...): Syntax

```js
myFunction(a, ...iterableObj, b)
[1, ...iterableObj, '4', 'five', 6]
{ ...obj, key: 'value' }
```

### Parameters

- `iterableObj`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 2 (assignment) or above that evaluates to an [iterable](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#the_iterable_protocol).
- `obj`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 2 (assignment) or above whose own enumerable properties are copied into the object literal.

### Return value

Spread syntax has no return value of its own. In a call or array literal, each value from `iterableObj` becomes a separate argument or array element. In an object literal, spreading copies property keys and their values from `obj`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/Spread_syntax. Licence: CC BY-SA 2.5, code examples CC0.
