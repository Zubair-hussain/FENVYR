# Element: mouseup event

The **`mouseup`** event is fired at an `Element` when a button on a pointing device (such as a mouse or trackpad) is released while the pointer is located inside it.

`mouseup` events are the counterpoint to `mousedown` events.

This behavior is different from `pointerup` events. When using a physical mouse, `mouseup` events fire whenever any button on a mouse is released. `pointerup` events fire only upon the last button release; previous button releases, while other buttons are held down, don't fire `pointerup` events.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("mouseup", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onmouseup = (event) => { }
```

## Event type

A `MouseEvent`. Inherits from `UIEvent` and `Event`.

## Examples

See [`mousemove` event](https://developer.mozilla.org/en-US/docs/Web/API/Element/mousemove_event#examples) for example code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/mouseup_event. Licence: CC BY-SA 2.5, code examples CC0.
