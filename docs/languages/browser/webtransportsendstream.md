# WebTransportSendStream

The `WebTransportSendStream` interface of the `WebTransport API` is a specialized `WritableStream` that is used to send outbound data in both unidirectional or bidirectional `WebTransport` streams.

The send stream is a [writable stream](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Using_writable_streams) of [`Uint8Array`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Uint8Array), that can be written to in order to send data to a server.
It additionally provides streaming features such as setting the send order, and getting stream statistics.

Objects of this type are not constructed directly.
When creating a unidirectional stream the `WebTransport.createUnidirectionalStream()` returns an object of this type for sending data.
When creating a bidirectional stream using `WebTransport.createBidirectionalStream()`, the method returns a `WebTransportBidirectionalStream`, and the send stream object can be obtained from its `writable` property.
When a bidirectional stream is initiated by the remote end, an object of this type can similarly be obtained using `WebTransport.incomingBidirectionalStreams`.

`WebTransportSendStream` is a [transferable object](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Transferable_objects).

## Instance properties

_Also inherits properties from its parent interface, `WritableStream`._

- `WebTransportSendStream.sendGroup`
  - : The `WebTransportSendGroup` that this stream is grouped under for the purposes of `sendOrder` prioritization.
- `WebTransportSendStream.sendOrder`
  - : Indicates the send priority of this stream relative to other streams for which the value has been set.

## Instance methods

_Also inherits methods from its parent interface, `WritableStream`._

- `WebTransportSendStream.getStats()`
  - : Returns a `Promise` that resolves with statistics related to this stream.
- `WebTransportSendStream.getWriter()`
  - : Returns a new `WebTransportWriter` object and locks the stream to it. While the stream is locked, no other writer can be acquired until this one is released.

## Examples

See [`WebTransport.incomingUnidirectionalStreams`](https://developer.mozilla.org/en-US/docs/Web/API/WebTransport/incomingUnidirectionalStreams) for an example of how to get a `ReadableStream` of `WebTransportSendStream` objects.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebTransportSendStream. Licence: CC BY-SA 2.5, code examples CC0.
