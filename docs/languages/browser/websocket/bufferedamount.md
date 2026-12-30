# WebSocket: bufferedAmount property

The **`WebSocket.bufferedAmount`** read-only property returns
the number of bytes of data that have been queued using calls to [`send()`](https://developer.mozilla.org/en-US/docs/Web/API/WebSocket/send) but
not yet transmitted to the network. This value resets to zero once all queued data has
been sent. This value does not reset to zero when the connection is closed; if you keep
calling [`send()`](https://developer.mozilla.org/en-US/docs/Web/API/WebSocket/send), this will continue to climb.

## Value

An `unsigned long`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSocket/bufferedAmount. Licence: CC BY-SA 2.5, code examples CC0.
