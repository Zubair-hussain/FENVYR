# Using WebSocketStream to write a client: Sending and receiving data

The `WebSocketStream` instance has an `opened` property — this returns a promise that fulfills with an object containing a `ReadableStream` and a `WritableStream` instance once the WebSocket connection is opened successfully:

```js
const { readable, writable } = await wss.opened;
```

Calling `getReader()` and `getWriter()` on these objects provides us with a `ReadableStreamDefaultReader` and a `WritableStreamDefaultWriter` respectively, which can be used to read from and write to the socket connection:

```js
const reader = readable.getReader();
const writer = writable.getWriter();
```

To write data to the socket, you can use `WritableStreamDefaultWriter.write()`:

```js
writer.write("My message");
```

To read data from the socket, you can continuously call `ReadableStreamDefaultReader.read()` until the stream has finished, which is indicated by `done` being `true`:

```js
while (true) {
  const { value, done } = await reader.read();
  if (done) {
    break;
  }

  // Process value in some way
}
```

The browser automatically controls the rate at which the client receives and sends data by applying backpressure when needed. If data is arriving faster than the client can `read()` it, the underlying Streams API exerts backpressure on the server. In addition, `write()` operations will only proceed if it is safe to do so.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebSockets_API/Using_WebSocketStream. Licence: CC BY-SA 2.5, code examples CC0.
