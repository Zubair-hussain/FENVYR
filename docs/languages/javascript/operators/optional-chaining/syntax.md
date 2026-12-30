# Optional chaining (?.): Syntax

```js
obj?.prop
obj?.[expr]
func?.(args)
```

### Parameters

- `obj`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 17 (access and call) or above.
- `prop`
  - : The [identifier name](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Lexical_grammar#identifiers) of the property to access.
- `expr`
  - : An expression of any [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table), evaluated only if `obj` is neither `null` nor `undefined`. Its value is coerced to a property key (a [string](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String#string_coercion) or symbol).
- `func`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 17 (access and call) or above that evaluates to a function, `null`, or `undefined`.
- `args`
  - : The arguments to pass to `func`, evaluated only if `func` is neither `null` nor `undefined`. Each argument can be a [spread argument](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Spread_syntax) or an expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 2 (assignment) or above.

### Return value

`undefined` if `obj` or `func` is `null` or `undefined`. Otherwise, the result of the property access or function call.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/Optional_chaining. Licence: CC BY-SA 2.5, code examples CC0.
