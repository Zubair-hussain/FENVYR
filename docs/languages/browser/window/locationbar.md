# Window: locationbar property

The **`locationbar`** read-only property of the `Window` interface returns the `locationbar` object.

This is one of a group of `Window` properties that contain a boolean `visible` property, that used to represent whether or not a particular part of a web browser's user interface was visible.

For privacy and interoperability reasons, the value of the `visible` property is now `false` if this `Window` is a popup, and `true` otherwise.

## Value

An object containing a single property:

- `visible` (read-only)
  - : A boolean property, `false` if this `Window` is a popup, and `true` otherwise.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/locationbar. Licence: CC BY-SA 2.5, code examples CC0.
