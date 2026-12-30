# Writing WebSocket client applications: Listening for the open event

Creating a `WebSocket` instance starts the process of establishing a connection to the server. Once the connection is established, the `open` event is fired, and after this point the socket is able to transmit data.

In the example code below, when the `open` event is fired, we start sending one "ping" message to the server every second, using the `Window.setInterval()` API:

```js
websocket.addEventListener("open", () => {
  log("CONNECTED");
  pingInterval = setInterval(() => {
    log(`SENT: ping: ${counter}`);
    websocket.send("ping");
  }, 1000);
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API/Writing_WebSocket_client_applications. Licence: CC BY-SA 2.5, code examples CC0.
