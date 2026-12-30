# Element: mousedown event

The **`mousedown`** event is fired at an `Element` when a pointing device button is pressed while the pointer is inside the element.

This differs from the `click` event in that `click` is fired after a full click action occurs; that is, the mouse button is pressed and released while the pointer remains inside the same element. `mousedown` is fired the moment the button is initially pressed.

This behavior is different from `pointerdown` events. When using a physical mouse, `mousedown` events fire whenever any button on a mouse is pressed down. `pointerdown` events fire only upon the first button press; subsequent button presses don't fire `pointerdown` events.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("mousedown", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onmousedown = (event) => { }
```

## Event type

A `MouseEvent`. Inherits from `UIEvent` and `Event`.

## Examples

See [`mousemove` event](https://developer.mozilla.org/en-US/docs/Web/API/Element/mousemove_event#examples) for example code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/mousedown_event. Licence: CC BY-SA 2.5, code examples CC0.
