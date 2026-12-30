# Window: moveBy() method

The **`moveBy()`** method of the `Window`
interface moves the current window by a specified amount.

> [!NOTE]
> This function moves the window relative to its current
> location. In contrast, `window.moveTo()` moves the window to an absolute
> location.

## Syntax

```js
moveBy(deltaX, deltaY)
```

### Parameters

- `deltaX`
  - : The number of pixels to move the window horizontally.
    Positive values are to the right, while negative values are to the left.
- `deltaY`
  - : The number of pixels to move the window vertically. Positive
    values are down, while negative values are up.

### Return value

None (`undefined`).

## Examples

This example moves the window 10 pixels to the right and 10 pixels up.

```js
function budge() {
  moveBy(10, -10);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/moveBy. Licence: CC BY-SA 2.5, code examples CC0.
