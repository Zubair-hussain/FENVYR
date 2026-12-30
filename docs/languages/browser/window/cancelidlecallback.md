# Window: cancelIdleCallback() method

The **`window.cancelIdleCallback()`** method cancels a callback
previously scheduled with `window.requestIdleCallback()`.

## Syntax

```js
cancelIdleCallback(handle)
```

### Parameters

- `handle`
  - : The ID value returned by `window.requestIdleCallback()` when the
    callback was established.

### Return value

None (`undefined`).

## Examples

See our [complete example](https://developer.mozilla.org/en-US/docs/Web/API/Background_Tasks_API#example)
in the article [Cooperative Scheduling of Background Tasks API](https://developer.mozilla.org/en-US/docs/Web/API/Background_Tasks_API).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/cancelIdleCallback. Licence: CC BY-SA 2.5, code examples CC0.
