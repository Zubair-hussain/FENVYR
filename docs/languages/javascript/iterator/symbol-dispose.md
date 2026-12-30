# Iterator.prototype[Symbol.dispose]()

The **`[Symbol.dispose]()`** method of `Iterator` instances implements the _disposable protocol_ and allows it to be disposed when used with `using`. It calls the `return()` method of `this`, if it exists.

## Syntax

```js
iterator[Symbol.dispose]()
```

### Parameters

None.

### Return value

None (`undefined`).

## Examples

### Declaring an iterator with `using`

The `Symbol.dispose` method is intended to be automatically called in a `using` declaration. This is useful if you have an iterator that you manually iterate over by calling its `next()` method; if you iterate it with `for...of` or something similar, then error handling and cleanup is done automatically.

```js
function* generateNumbers() {
  try {
    yield 1;
    yield 2;
    yield 3;
  } finally {
    console.log("Cleaning up");
  }
}

function doSomething() {
  using numbers = generateNumbers();
  const res1 = numbers.next();
  // Not iterating the rest of the numbers
  // Before the function exits, the async iterator is disposed
  // Logs "Cleaning up"
}

doSomething();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Iterator/Symbol.dispose. Licence: CC BY-SA 2.5, code examples CC0.
