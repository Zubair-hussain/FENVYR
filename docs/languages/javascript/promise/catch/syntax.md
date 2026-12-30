# Promise.prototype.catch(): Syntax

```js
promiseInstance.catch(onRejected)
```

### Parameters

- `onRejected`
  - : A function to asynchronously execute when this promise becomes rejected. Its return value becomes the fulfillment value of the promise returned by `catch()`. The function is called with the following arguments:
    - `reason`
      - : The value that the promise was rejected with.

### Return value

Returns a new `Promise`. This new promise is always pending when returned, regardless of the current promise's status. If `onRejected` is called, the returned promise will resolve based on the return value of this call, or reject with the thrown error from this call. If the current promise fulfills, `onRejected` is not called and the returned promise fulfills to the same value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Promise/catch. Licence: CC BY-SA 2.5, code examples CC0.
