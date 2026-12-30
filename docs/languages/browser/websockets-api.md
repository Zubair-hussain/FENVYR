# WebSocket API (WebSockets)

The **WebSocket API** makes it possible to open a two-way interactive communication session between the user's browser and a server. With this API, you can send messages to a server and receive responses without having to poll the server for a reply.

The `WebSocket` interface doesn't support [backpressure](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Concepts#backpressure). As a result, when messages arrive faster than the application can process them, it will either fill up the device's memory by buffering those messages, become unresponsive due to 100% CPU usage, or both. If backpressure is an issue, use the [WebTransport API](https://developer.mozilla.org/en-US/docs/Web/API/WebTransport_API) instead: it supports backpressure and many other features not supported by `WebSocket`, such as unidirectional streams, out-of-order delivery, and unreliable data transmission via datagrams. The `WebSocketStream` interface is an earlier attempt to solve the backpressure issue, but it is non-standard and less well-supported than the Web Transport API.

> [!NOTE]
> If a page has an open WebSocket connection, the browser may not add it to the bfcache. It's therefore good practice to close the connection when the user has finished with the page. See [working with the bfcache](https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API/Writing_WebSocket_client_applications#working_with_the_bfcache).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API. Licence: CC BY-SA 2.5, code examples CC0.
