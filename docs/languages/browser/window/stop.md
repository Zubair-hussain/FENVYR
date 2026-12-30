# Window: stop() method

The **`window.stop()`** stops further resource loading in the current
browsing context, equivalent to the stop button in the browser.

Because of how scripts are executed, this method cannot interrupt its parent
document's loading, but it will stop its images, new windows, and other still-loading
objects.

## Syntax

```js
stop()
```

### Parameters

None.

### Return value

None (`undefined`).

## Examples

```js
window.stop();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/stop. Licence: CC BY-SA 2.5, code examples CC0.
