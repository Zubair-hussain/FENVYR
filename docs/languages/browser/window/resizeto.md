# Window: resizeTo() method

The **`Window.resizeTo()`** method dynamically resizes the
window.

## Syntax

```js
resizeTo(width, height)
```

### Parameters

- `width`
  - : An integer representing the new `outerWidth` in
    pixels (including scroll bars, title bars, etc.).
- `height`
  - : An integer value representing the new
    `outerHeight` in pixels (including scroll bars,
    title bars, etc.).

### Return value

None (`undefined`).

## Examples

This function resizes the window so that it takes up one quarter of the available
screen. See the `Screen.availWidth` and `Screen.availHeight`
properties.

```js
function quarter() {
  window.resizeTo(window.screen.availWidth / 2, window.screen.availHeight / 2);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/resizeTo. Licence: CC BY-SA 2.5, code examples CC0.
