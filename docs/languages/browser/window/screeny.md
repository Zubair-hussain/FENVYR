# Window: screenY property

The **`screenY`** read-only property of the `Window` interface returns the vertical distance, in CSS pixels, from the top border of the user's browser window to the top side of the screen.

> [!NOTE]
> `Window.screenTop` is an alias of the older `screenY` property. `screenTop` was originally supported only in IE but was introduced everywhere due to popularity.

## Value

A number equal to the number of CSS pixels from the top edge of the browser window to the top edge of the screen.

## Examples

In our [screenleft-screentop](https://mdn.github.io/dom-examples/screenleft-screentop/) example, you'll see a canvas onto which has been drawn a circle. In this example we are using `Window.screenLeft`/`Window.screenTop` plus `Window.requestAnimationFrame()` to constantly redraw the circle in the same physical position on the screen, even if the window position is moved.

See `Window.screenLeft` for more information.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/screenY. Licence: CC BY-SA 2.5, code examples CC0.
