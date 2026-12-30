# yield*

The **`yield*`** operator can be used within generator (sync or async) functions to delegate to another [iterable](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols#the_iterable_protocol) object, such as a `Generator`. Inside async generator functions, it can additionally be used to delegate to another async iterable object, such as an `AsyncGenerator`.

```js
function* func1() {
  yield 42;
}

function* func2() {
  yield* func1();
}

const iterator = func2();

console.log(iterator.next().value);
// Expected output: 42
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Operators/yield*. Licence: CC BY-SA 2.5, code examples CC0.
