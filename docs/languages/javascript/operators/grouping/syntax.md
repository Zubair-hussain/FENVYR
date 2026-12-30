# Grouping operator ( ): Syntax

```js
(expression)
```

### Parameters

- `expression`
  - : An expression of any [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table), including [comma-joined](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Comma_operator) expressions.

### Return value

The result of `expression`. Grouping preserves references, so `(obj.method)()` calls the method with `obj` as its `this` value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/Grouping. Licence: CC BY-SA 2.5, code examples CC0.
