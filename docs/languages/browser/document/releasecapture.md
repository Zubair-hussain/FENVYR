# Document: releaseCapture() method

> This is not standard.

The **`releaseCapture()`** method releases mouse capture if
it's currently enabled on an element within this document.
Once mouse capture is released, mouse events will no longer all be directed to the element on which capture is enabled.

Enabling mouse capture on an element is done by calling `element.setCapture()`.

## Syntax

```js
releaseCapture()
```

### Parameters

None.

### Return value

None (`undefined`).

## Examples

See the [example](https://developer.mozilla.org/en-US/docs/Web/API/Element/setCapture#examples) for
`element.setCapture()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/releaseCapture. Licence: CC BY-SA 2.5, code examples CC0.
