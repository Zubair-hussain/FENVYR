# Window: scrollMaxY property

> This is not standard.

The **`Window.scrollMaxY`** read-only property returns the
maximum number of pixels that the document can be scrolled vertically.

## Value

A number.

## Examples

```js
// Scroll to the bottom of the page
let maxY = window.scrollMaxY;

window.scrollTo(0, maxY);
```

## Notes

Do not use this property to get the total document height, which is not equivalent to
`window.innerHeight` + window\.scrollMaxY, because
`window.innerHeight` includes the width of any visible horizontal
scrollbar, thus the result would exceed the total document height by the width of any
visible horizontal scrollbar. Instead use
`document.body.scrollHeight`. See also
`window.scrollMaxX` and `window.scrollTo`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/scrollMaxY. Licence: CC BY-SA 2.5, code examples CC0.
