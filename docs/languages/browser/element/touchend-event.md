# Element: touchend event

The `touchend` event fires when one or more touch points are removed from the touch surface. Remember that it is possible to get a [`touchcancel`](https://developer.mozilla.org/en-US/docs/Web/API/Element/touchcancel_event) event instead.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("touchend", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
ontouchend = (event) => { }
```

## Event type

A `TouchEvent`. Inherits from `Event`.

## Examples

Code samples for those events are available on the dedicated page: [Touch events](https://developer.mozilla.org/en-US/docs/Web/API/Touch_events).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/touchend_event. Licence: CC BY-SA 2.5, code examples CC0.
