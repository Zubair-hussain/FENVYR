# WebSocket: error event

The `error` event is fired when a connection with a `WebSocket` has been closed due to an error (some data couldn't be sent for example).

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("error", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onerror = (event) => { }
```

## Event type

A generic `Event`.

## Examples

```js
// Create WebSocket connection
const socket = new WebSocket("ws://localhost:8080");

// Listen for possible errors
socket.addEventListener("error", (event) => {
  console.log("WebSocket error: ", event);
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSocket/error_event. Licence: CC BY-SA 2.5, code examples CC0.
