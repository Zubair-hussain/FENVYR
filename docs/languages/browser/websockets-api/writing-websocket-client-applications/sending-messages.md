# Writing WebSocket client applications: Sending messages

We've already seen that once the connection is established, we can use the `send()` method to send messages to the server:

```js
websocket.addEventListener("open", () => {
  log("CONNECTED");
  pingInterval = setInterval(() => {
    log(`SENT: ping: ${counter}`);
    websocket.send("ping");
  }, 1000);
});
```

In our example we send text, but you can also send binary data as a `Blob`, `ArrayBuffer`, `TypedArray`, or `DataView`.

A common approach is to use JSON to send serialized JavaScript objects as text. For example, instead of just sending the text message "ping", our client could send a serialized object including the number of messages exchanged so far:

```js
const message = {
  iteration: counter,
  content: "ping",
};
websocket.send(JSON.stringify(message));
```

The `send()` method is asynchronous: it does not wait for the data to be transmitted before returning to the caller. It just adds the data to its internal buffer and begins the process of transmission. The `WebSocket.bufferedAmount` property represents the number of bytes that have not yet been transmitted. Note that the WebSockets protocol uses UTF-8 to encode text, so `bufferedAmount` is calculated based on the UTF-8 encoding of any buffered text data.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API/Writing_WebSocket_client_applications. Licence: CC BY-SA 2.5, code examples CC0.
