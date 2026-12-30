# Window: frameElement property

The **`frameElement`** read-only property of the `Window` interface returns the element (such as `<iframe>` or `<object>`) in which the window is embedded.

> [!NOTE]
> Despite this property's name, it works for documents embedded
> within any embedding point, including `<object>`,
> `<iframe>`, or `<embed>`.

## Value

The element which the window is embedded into. If the window isn't embedded into
another document, or if the document into which it's embedded has a different
origin, the value is [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null) instead.

## Examples

```js
const frameEl = window.frameElement;
// If we're embedded, change the containing element's URL to 'https://mozilla.org/'
if (frameEl) {
  frameEl.src = "https://mozilla.org/";
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/frameElement. Licence: CC BY-SA 2.5, code examples CC0.
