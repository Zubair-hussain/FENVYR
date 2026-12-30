# Window: moveTo() method

The **`moveTo()`** method of the `Window`
interface moves the current window to the specified coordinates.

> [!NOTE]
> This function moves the window to an absolute location. In
> contrast, `window.moveBy()` moves the window relative to its current
> location.

## Syntax

```js
moveTo(x, y)
```

### Parameters

- `x`
  - : The horizontal coordinate to be moved to.
- `y`
  - : The vertical coordinate to be moved to.

### Return value

None (`undefined`).

## Examples

This example moves the window to the top-left corner of the screen.

```js
function origin() {
  window.moveTo(0, 0);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/moveTo. Licence: CC BY-SA 2.5, code examples CC0.
