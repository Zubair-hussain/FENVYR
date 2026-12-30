# Using WebSocketStream to write a client

The `WebSocketStream` API is a `Promise`-based alternative to `WebSocket` for creating and using client-side WebSocket connections. `WebSocketStream` uses the [Streams API](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API) to handle receiving and sending messages, meaning that socket connections can take advantage of stream [backpressure](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Concepts#backpressure) automatically (no additional action required by the developer), regulating the speed of reading or writing to avoid bottlenecks in the application.

This article explains how to use the `WebSocketStream` API to create a WebSocket client.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API/Using_WebSocketStream. Licence: CC BY-SA 2.5, code examples CC0.
