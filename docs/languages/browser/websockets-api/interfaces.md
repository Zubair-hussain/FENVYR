# WebSocket API (WebSockets): Interfaces

- [`WebSocket`](https://developer.mozilla.org/en-US/docs/Web/API/WebSocket)
  - : The primary interface for connecting to a WebSocket server and then sending and receiving data on the connection.
- [`WebSocketStream`](https://developer.mozilla.org/en-US/docs/Web/API/WebSocketStream) (not standard)
  - : Promise-based interface for connecting to a WebSocket server; uses [streams](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API) to send and receive data on the connection.
- [`CloseEvent`](https://developer.mozilla.org/en-US/docs/Web/API/CloseEvent)
  - : The event sent by the WebSocket object when the connection closes.
- [`MessageEvent`](https://developer.mozilla.org/en-US/docs/Web/API/MessageEvent)
  - : The event sent by the WebSocket object when a message is received from the server.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API. Licence: CC BY-SA 2.5, code examples CC0.
