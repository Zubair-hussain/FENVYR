# AbortController: abort() method

The **`abort()`** method of the `AbortController` interface aborts an asynchronous operation before it has completed.
This is able to abort [fetch requests](https://developer.mozilla.org/en-US/docs/Web/API/Window/fetch), the consumption of any response bodies, or streams.

## Syntax

```js
abort()
abort(reason)
```

### Parameters

- `reason` (optional)
  - : The reason why the operation was aborted, which can be any JavaScript value.
    If not specified, the reason is set to "AbortError" `DOMException`.

### Return value

None (`undefined`).

## Examples

See the [`AbortSignal` page](https://developer.mozilla.org/en-US/docs/Web/API/AbortSignal#examples) for usage examples.

You can find a [full working example on GitHub](https://github.com/mdn/dom-examples/tree/main/abort-api); you can also see it [running live](https://mdn.github.io/dom-examples/abort-api/).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AbortController/abort. Licence: CC BY-SA 2.5, code examples CC0.
