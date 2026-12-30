# UI Events: Interfaces

- `CompositionEvent`
  - : Passed into handlers for composition events. Composition events enable a user to enter characters that might not be available on the physical keyboard.
- `FocusEvent`
  - : Passed into handlers for focus events, which are associated with elements receiving or losing focus.
- `InputEvent`
  - : Passed into handlers for input events, which are associated with the user entering some input; for example, using an `<input>` element.
- `KeyboardEvent`
  - : Passed into handlers for keyboard up/down events.
- `MouseEvent`
  - : Passed into event handlers for mouse events, including mouse move, mousing over and out, and mouse button up or down. Note that `auxclick`, `click`, and `dblclick` events are passed `PointerEvent` objects.
- `MouseScrollEvent` (deprecated)
  - : Deprecated, Firefox-only, non-standard interface for scroll events. Use `WheelEvent` instead.
- `MutationEvent` (deprecated)
  - : Passed into mutation event handlers, which were designed to allow notifications of changes to the DOM. Now deprecated: use `MutationObserver` instead.
- `UIEvent`
  - : A base from which other UI events inherit, and also the event interface passed into some events such as `load` and `unload`.
- `WheelEvent`
  - : Passed into the handler for the `wheel` event, which fires when the user rotates a mouse wheel or similar user interface component such as a touchpad.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/UI_Events. Licence: CC BY-SA 2.5, code examples CC0.
