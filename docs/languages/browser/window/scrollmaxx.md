# Window: scrollMaxX property

> This is not standard.

The **`Window.scrollMaxX`** read-only property returns the
maximum number of pixels that the document can be scrolled horizontally.

## Value

A number.

## Examples

```js
// Scroll to right edge of the page
let maxX = window.scrollMaxX;

window.scrollTo(maxX, 0);
```

## Notes

Do not use this property to get the total document width, which is not equivalent to [window.innerWidth](https://developer.mozilla.org/en-US/docs/Web/API/Window/innerWidth) + window\.scrollMaxX,
because `window.innerWidth` includes the width of any visible vertical
scrollbar, thus the result would exceed the total document width by the width of any
visible vertical scrollbar. Instead use
`document.body.scrollWidth`. See also
`window.scrollMaxY`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/scrollMaxX. Licence: CC BY-SA 2.5, code examples CC0.
