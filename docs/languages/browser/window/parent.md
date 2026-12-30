# Window: parent property

The **`parent`** read-only property of the `Window` interface is a reference to the parent of the current window or subframe.

If a window does not have a parent, its `parent` property is a reference to
itself.

When a window is loaded in an `<iframe>`, `<object>`, or
`<frame>`, its parent is the window with the element embedding the
window.

## Value

A `Window` or `<iframe>` object.

## Examples

```js
if (window.parent !== window.top) {
  // We're deeper than one down
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/parent. Licence: CC BY-SA 2.5, code examples CC0.
