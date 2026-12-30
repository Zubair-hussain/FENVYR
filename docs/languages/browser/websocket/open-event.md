# WebSocket: open event

The `open` event is fired when a connection with a `WebSocket` is opened.

## Syntax

Use the event name in `addEventListener()`:

```js
addEventListener("open", (event) => { })
```

Alternatively, assign to the [event handler property](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model/Events#using_onevent_properties) of the interface:

```js
onopen = (event) => { }
```

## Event type

A generic `Event`.

## Examples

```js
// Create WebSocket connection.
const socket = new WebSocket("ws://localhost:8080");

// Connection opened
socket.addEventListener("open", (event) => {
  socket.send("Hello Server!");
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSocket/open_event. Licence: CC BY-SA 2.5, code examples CC0.
