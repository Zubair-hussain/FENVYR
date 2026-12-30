# Promise.resolve(): Syntax

```js
Promise.resolve(value)
```

### Parameters

- `value`
  - : Argument to be resolved by this `Promise`. Can also be a `Promise` or a thenable to resolve.

### Return value

A `Promise` that is resolved with the given value, or the promise passed as value, if the value was a promise object. A resolved promise can be in any of the states — fulfilled, rejected, or pending. For example, resolving a rejected promise will still result in a rejected promise.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Promise/resolve. Licence: CC BY-SA 2.5, code examples CC0.
