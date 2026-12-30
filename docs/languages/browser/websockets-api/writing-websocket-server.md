# Writing a WebSocket server in C#

If you would like to use the WebSocket API, it is useful if you have a server. In this article I will show you how to write one in C#. You can do it in any server-side language, but to keep things simple and more understandable, I chose Microsoft's language.

This learning example demonstrates the handshake and basic message framing defined by [RFC 6455](https://datatracker.ietf.org/doc/html/rfc6455).

> [!WARNING]
> This is not a complete WebSocket implementation: for example, its receive loop does not buffer partial frames or handle control frames and fragmented messages. Use a WebSocket library for a production server.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API/Writing_WebSocket_server. Licence: CC BY-SA 2.5, code examples CC0.
