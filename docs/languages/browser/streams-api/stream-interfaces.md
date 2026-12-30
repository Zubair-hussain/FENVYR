# Streams API: Stream interfaces

### Readable streams

- `ReadableStream`
  - : Represents a readable stream of data. It can be used to handle response streams of the [Fetch API](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API), or developer-defined streams (e.g., a custom `ReadableStream()` constructor).
- `ReadableStreamDefaultReader`
  - : Represents a default reader that can be used to read stream data supplied from a network (e.g., a fetch request).
- `ReadableStreamDefaultController`
  - : Represents a controller allowing control of a `ReadableStream`'s state and internal queue. Default controllers are for streams that are not byte streams.

### Writable streams

- `WritableStream`
  - : Provides a standard abstraction for writing streaming data to a destination, known as a sink. This object comes with built-in backpressure and queuing.
- `WritableStreamDefaultWriter`
  - : Represents a default writable stream writer that can be used to write chunks of data to a writable stream.
- `WritableStreamDefaultController`
  - : Represents a controller allowing control of a `WritableStream`'s state. When constructing a `WritableStream`, the underlying sink is given a corresponding `WritableStreamDefaultController` instance to manipulate.

### Transform Streams

- `TransformStream`
  - : Represents an abstraction for a stream object that transforms data as it passes through a [pipe chain](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Concepts#pipe_chains) of stream objects.
- `TransformStreamDefaultController`
  - : Provides methods to manipulate the `ReadableStream` and `WritableStream` associated with a transform stream.

### Related stream APIs and operations

- `ByteLengthQueuingStrategy`
  - : Provides a built-in byte length queuing strategy that can be used when constructing streams.
- `CountQueuingStrategy`
  - : Provides a built-in chunk counting queuing strategy that can be used when constructing streams.

### Extensions to other APIs

- `Request`
  - : When a new `Request` object is constructed, you can pass it a `ReadableStream` in the `body` property of its `RequestInit` dictionary. This `Request` could then be passed to a `fetch()` to commence fetching the stream.
- `Response.body`
  - : The response body returned by a successful [fetch request](https://developer.mozilla.org/en-US/docs/Web/API/Window/fetch) is exposed by default as a `ReadableStream`, and can have a reader attached to it, etc.

### ByteStream-related interfaces

- `ReadableStreamBYOBReader`
  - : Represents a BYOB ("bring your own buffer") reader that can be used to read stream data supplied by the developer (e.g., a custom `ReadableStream()` constructor).
- `ReadableByteStreamController`
  - : Represents a controller allowing control of a `ReadableStream`'s state and internal queue. Byte stream controllers are for byte streams.
- `ReadableStreamBYOBRequest`
  - : Represents a pull into request in a `ReadableByteStreamController`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Streams_API. Licence: CC BY-SA 2.5, code examples CC0.
