# Element: webkitmouseforcewillbegin event

> This is not standard.

Safari for macOS fires the non-standard **`webkitmouseforcewillbegin`** event at an `Element` before firing the initial `mousedown` event.

This offers the opportunity to tell the system not to trigger any default Force Touch actions if and when the click turns into a [Force Touch events](https://developer.mozilla.org/en-US/docs/Web/API/Force_Touch_events).

To instruct macOS not to engage any default Force Touch actions if the user apply enough pressure to activate a Force Touch event, call `preventDefault()` on the `webkitmouseforcewillbegin` event object.

**`webkitmouseforcewillbegin`** is a proprietary, WebKit-specific event. It is part of the [Force Touch events](https://developer.mozilla.org/en-US/docs/Web/API/Force_Touch_events) feature.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("webkitmouseforcewillbegin", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onwebkitmouseforcewillbegin = (event) => { }
```

## Event type

A `MouseEvent`. Inherits from `UIEvent` and `Event`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/webkitmouseforcewillbegin_event. Licence: CC BY-SA 2.5, code examples CC0.
