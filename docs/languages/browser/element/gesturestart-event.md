# Element: gesturestart event

> This is not standard.

The **`gesturestart`** event is fired when multiple fingers contact the touch surface, thus starting a new gesture. During the gesture, `gesturechange` events will be fired. When the gesture has ended, a `gestureend` event will be fired.

It is a proprietary event specific to WebKit.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("gesturestart", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
ongesturestart = (event) => { }
```

## Event type

A `GestureEvent`. Inherits from `Event`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/gesturestart_event. Licence: CC BY-SA 2.5, code examples CC0.
