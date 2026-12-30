# Using WebSocketStream to write a client: Creating a WebSocketStream object

To create a WebSocket client, you first need to create a new `WebSocketStream` instance using the `WebSocketStream()` constructor. In its simplest form, it takes the URL of the WebSocket server as an argument:

```js
const wss = new WebSocketStream("wss://example.com/wss");
```

It can also take an `options` object containing custom protocols and/or an `AbortSignal`. The `AbortSignal` can be used to abort the connection attempt before the [handshake](https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API/Writing_WebSocket_servers#the_websocket_handshake) has completed (that is, before the `opened` promise resolves). It is typically used to implement a connection timeout. For example, the following code will time out if the handshake takes more than 5 seconds to complete:

```js
const controller = new AbortController();
const queueWSS = new WebSocketStream("wss://example.com/queue", {
  protocols: ["amqp", "mqtt"],
  signal: AbortSignal.timeout(5000),
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API/Using_WebSocketStream. Licence: CC BY-SA 2.5, code examples CC0.
