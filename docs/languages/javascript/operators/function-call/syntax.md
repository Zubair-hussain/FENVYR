# Function call expression: Syntax

```js
fn()
fn(arg1)
fn(arg1, arg2)
fn(arg1, arg2, /* …, */ argN)
```

### Parameters

- `fn`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 17 (access and call) or above. The result must be a callable function. Usually an identifier, a [property access](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Property_accessors), or a function literal expression (the IIFE pattern).
- `arg1`, …, `argN` (optional)
  - : Each argument can be a [spread argument](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Spread_syntax) or an expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 2 (assignment) or above.

### Return value

- If the function is a normal function, its whole body is evaluated. The call expression evaluates to its return value, or `undefined` if the end of the function body is reached without encountering a `return` statement.
- If the function is an [async function](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/async_function), its body is evaluated up to the first `await` expression or the function's completion. The call expression evaluates to a pending `Promise` if an `await` is encountered, or a promise [resolved](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Promise#description) to the return value if the function exits without encountering `await`.
- If the function is a [generator function](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/function*), the call expression evaluates to a new `Generator` object. The function body starts executing on the first call to the generator's `next()` method.
- If the function is an [async generator function](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/async_function*), the call expression evaluates to a new `AsyncGenerator` object. The function body starts executing on the first call to the generator's `next()` method, which returns a promise for the next iterator result.

### Exceptions

- `TypeError`
  - : Thrown if `fn` is not callable, which includes cases where it isn't a function (`typeof fn !== "function"`), it's a [class](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Classes), or it throws unconditionally when called (like `Map()`, which must be constructed with `new` instead).

The call expression also propagates uncaught errors from evaluating the function body:

- If the function is a normal function, uncaught errors thrown from the function body become errors of the call expression.
- If the function is an async function, uncaught errors cause the returned promise to reject.
- If the function is a generator function, uncaught errors become errors of the `next()` method.
- If the function is an async generator function, uncaught errors cause the promise returned by the `next()` method to reject.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/Function_call. Licence: CC BY-SA 2.5, code examples CC0.
