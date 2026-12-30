# Element: webkitmouseforcedown event

> This is not standard.

After a `mousedown` event has been fired at the element, if and when sufficient pressure has been applied to the mouse or trackpad button to qualify as a "force click," Safari begins sending **`webkitmouseforcedown`** events to the element.

**`webkitmouseforcedown`** is a proprietary, WebKit-specific event. It is part of the [Force Touch events](https://developer.mozilla.org/en-US/docs/Web/API/Force_Touch_events) feature.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("webkitmouseforcedown", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onwebkitmouseforcedown = (event) => { }
```

## Event type

A `MouseEvent`. Inherits from `UIEvent` and `Event`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/webkitmouseforcedown_event. Licence: CC BY-SA 2.5, code examples CC0.
