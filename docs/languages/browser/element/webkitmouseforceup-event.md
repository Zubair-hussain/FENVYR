# Element: webkitmouseforceup event

> This is not standard.

The non-standard **`webkitmouseforceup`** event is fired by Safari at an `Element` some time after the `webkitmouseforcedown` event, when pressure on the button has been reduced sufficiently to end the "force click".

**`webkitmouseforceup`** is a proprietary, WebKit-specific event. It is part of the [Force Touch events](https://developer.mozilla.org/en-US/docs/Web/API/Force_Touch_events) feature.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("webkitmouseforceup", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onwebkitmouseforceup = (event) => { }
```

## Event type

A `MouseEvent`. Inherits from `UIEvent` and `Event`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/webkitmouseforceup_event. Licence: CC BY-SA 2.5, code examples CC0.
