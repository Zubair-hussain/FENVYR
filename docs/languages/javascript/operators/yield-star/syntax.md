# yield*: Syntax

```js
yield* expression
```

### Parameters

- `expression`
  - : An expression with [precedence](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Operator_precedence#table) 2 (assignment) or above that evaluates to an [iterable](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#the_iterable_protocol). In an async generator, it can also evaluate to an [async iterable](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#the_async_iterator_and_async_iterable_protocols).

### Return value

The `value` property of the iterator's final result (the one whose `done` property is truthy).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/yield*. Licence: CC BY-SA 2.5, code examples CC0.
