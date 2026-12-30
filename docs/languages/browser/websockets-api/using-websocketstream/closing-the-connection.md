# Using WebSocketStream to write a client: Closing the connection

To close a connection, call the `WebSocketStream.close()` method, optionally passing a [closing code](https://developer.mozilla.org/en-US/docs/Web/API/CloseEvent/code#value) and reason:

```js
wss.close({
  closeCode: 4000,
  reason: "Night draws to a close",
});
```

> [!NOTE]
> Depending on the server setup and status code you use, the server may choose to ignore a custom code in favor of a valid code that is correct for the closing reason.

Closing the underlying `WritableStream` or `WritableStreamDefaultWriter` also closes the connection.

To handle connection closure, wait for the `closed` promise to resolve:

```js
const { closeCode, reason } = await wss.closed;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API/Using_WebSocketStream. Licence: CC BY-SA 2.5, code examples CC0.
