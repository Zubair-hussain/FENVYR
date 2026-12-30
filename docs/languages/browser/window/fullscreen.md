# Window: fullScreen property

> This is not standard.

The **`fullScreen`** property of the `Window`
interface indicates whether the window is displayed in fullscreen mode or not.

Switching between regular window and full screen will fire the "resize" event on the
corresponding window.

## Value

A boolean value with `true` meaning that the window is in fullscreen mode and `false` meaning it isn't.

## Examples

```js
if (window.fullScreen) {
  // it's fullscreen!
} else {
  // not fullscreen!
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/fullScreen. Licence: CC BY-SA 2.5, code examples CC0.
