# Window: top property

The **`top`** read-only property of the `Window` interface returns a reference to the topmost window in the window hierarchy.

## Value

The reference to the topmost window.

## Notes

Where the `window.parent` property returns the immediate parent of the
current window, `window.top` returns the topmost window in the hierarchy of
window objects.

This property is especially useful when you are dealing with a window that is in a
subframe of a parent or parents, and you want to get to the top-level frameset.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/top. Licence: CC BY-SA 2.5, code examples CC0.
