# WebTransport API: Interfaces

- `WebTransport`
  - : Provides functionality to enable a user agent to connect to an HTTP/3 server, initiate reliable and unreliable transport in either or both directions, and close the connection once it is no longer needed.
- `WebTransportBidirectionalStream`
  - : Represents a bidirectional stream created by a server or a client that can be used for reliable transport. Provides access to a `ReadableStream` for reading incoming data, and a `WritableStream` for writing outgoing data.
- `WebTransportDatagramDuplexStream`
  - : Represents a duplex stream that can be used for unreliable transport of datagrams between client and server. Provides access to a `ReadableStream` for reading incoming datagrams, a `WritableStream` for writing outgoing datagrams, and various settings and statistics related to the stream.
- `WebTransportError`
  - : Represents an error related to the WebTransport API, which can arise from server errors, network connection problems, or client-initiated abort operations (for example, arising from a `WritableStream.abort()` call).
- `WebTransportReceiveStream`
  - : Provides streaming features for an incoming WebTransport unidirectional or bidirectional `WebTransport` stream.
- `WebTransportSendStream`
  - : Provides streaming features for an outgoing WebTransport unidirectional or bidirectional `WebTransport` stream.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebTransport_API. Licence: CC BY-SA 2.5, code examples CC0.
