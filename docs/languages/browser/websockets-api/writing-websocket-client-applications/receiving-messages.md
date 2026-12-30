# Writing WebSocket client applications: Receiving messages

To receive messages from the server, we listen for the `message` event.

Our message event handler logs the received message, and increments our count of the number of message exchanges that have occurred:

```js
websocket.addEventListener("message", (e) => {
  log(`RECEIVED: ${e.data}: ${counter}`);
  counter++;
});
```

The server can also send binary data, which is exposed to clients as a `Blob` or an `ArrayBuffer`, based on the value of the `WebSocket.binaryType` property.

As we saw for sending messages, the server can also send JSON strings, which the client can then parse into an object:

```js
websocket.addEventListener("message", (e) => {
  const message = JSON.parse(e.data);
  log(`RECEIVED: ${message.iteration}: ${message.content}`);
  counter++;
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API/Writing_WebSocket_client_applications. Licence: CC BY-SA 2.5, code examples CC0.
