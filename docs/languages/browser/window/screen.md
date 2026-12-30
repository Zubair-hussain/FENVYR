# Window: screen property

The **`screen`** read-only property of the `Window` interface returns a reference to the screen object associated with the window. The `screen` object, implementing the `Screen` interface, is a special object for inspecting properties of the screen on which the current window is being rendered.

## Value

A `Screen` object.

## Examples

```js
if (screen.pixelDepth < 8) {
  // use low-color version of page
} else {
  // use regular, colorful page
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/screen. Licence: CC BY-SA 2.5, code examples CC0.
