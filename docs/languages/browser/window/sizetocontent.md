# Window: sizeToContent() method

> This is not standard.

The **`Window.sizeToContent()`** method sizes the window
according to its content. In order for it to work, the DOM content should be loaded when
this function is called—for example, once the `DOMContentLoaded` event has
been thrown.

Since Firefox 20, the minimal size of the window is clamped to prevent the window from
being too small for the user to interact with.

## Syntax

```js
sizeToContent()
```

### Parameters

None.

### Return value

None (`undefined`).

## Examples

```js
window.sizeToContent();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/sizeToContent. Licence: CC BY-SA 2.5, code examples CC0.
