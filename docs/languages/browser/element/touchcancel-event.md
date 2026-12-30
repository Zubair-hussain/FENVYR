# Element: touchcancel event

The `touchcancel` event is fired when one or more touch points have been disrupted in an implementation-specific manner.

Some examples of situations that will trigger a `touchcancel` event:

- A hardware event occurs that cancels the touch activities. This may include, for example, the user switching applications using an application switcher interface or the "home" button on a mobile device.
- The device's screen orientation is changed while the touch is active.
- The browser decides that the user started touch input accidentally. This can happen if, for example, the hardware supports palm rejection to prevent a hand resting on the display while using a stylus from accidentally triggering events.
- The `touch-action` CSS property prevents the input from continuing.
- When the user interacts with too many fingers simultaneously, the browser can fire this event for all existing pointers (even if the user is still touching the screen).

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("touchcancel", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
ontouchcancel = (event) => { }
```

## Event type

A `TouchEvent`. Inherits from `Event`.

## Examples

Code samples for those events are available on the dedicated page: [Touch events](https://developer.mozilla.org/en-US/docs/Web/API/Touch_events).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/touchcancel_event. Licence: CC BY-SA 2.5, code examples CC0.
