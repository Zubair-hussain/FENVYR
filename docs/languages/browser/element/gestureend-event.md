# Element: gestureend event

> This is not standard.

The **`gestureend`** event is fired when there are no longer multiple fingers contacting the touch surface, thus ending the gesture.

It is a proprietary event specific to WebKit.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("gestureend", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
ongestureend = (event) => { }
```

## Event type

A `GestureEvent`. Inherits from `Event`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/gestureend_event. Licence: CC BY-SA 2.5, code examples CC0.
