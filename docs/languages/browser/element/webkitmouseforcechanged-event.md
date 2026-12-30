# Element: webkitmouseforcechanged event

> This is not standard.

The non-standard **`webkitmouseforcechanged`** event is fired by Safari each time the amount of pressure changes on the trackpad/touchscreen.

**`webkitmouseforcechanged`** is a proprietary, WebKit-specific event introduced by Apple to support their [Force Touch events](https://developer.mozilla.org/en-US/docs/Web/API/Force_Touch_events) feature.

This event first fires after the `mousedown` event and stops firing before the `mouseup` event.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("webkitmouseforcechanged", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onwebkitmouseforcechanged = (event) => { }
```

## Event type

A `MouseEvent`. Inherits from `UIEvent` and `Event`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/webkitmouseforcechanged_event. Licence: CC BY-SA 2.5, code examples CC0.
