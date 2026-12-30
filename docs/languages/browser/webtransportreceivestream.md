# WebTransportReceiveStream

The `WebTransportReceiveStream` interface of the `WebTransport API` is a `ReadableStream` that can be used to read from an incoming unidirectional or bidirectional `WebTransport` stream.

The stream is a [readable byte stream](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Using_readable_byte_streams) of [`Uint8Array`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Uint8Array), and can be consumed using either a BYOB reader ([`ReadableStreamBYOBReader`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStreamBYOBReader)) or the default reader ([`ReadableStreamDefaultReader`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStreamDefaultReader)).

Objects of this type are not constructed directly.
Instead they are obtained using the [`WebTransport.incomingUnidirectionalStream`](https://developer.mozilla.org/en-US/docs/Web/API/WebTransport/incomingUnidirectionalStreams) property.

`WebTransportReceiveStream` is a [transferable object](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Transferable_objects).

## Instance properties

_Inherits properties from its parent interface, `ReadableStream`._

## Instance methods

_Also inherits properties from its parent interface, `ReadableStream`._

- `WebTransportReceiveStream.getStats()`
  - : Returns a `Promise` that resolves with statistics related to this stream.

## Examples

See [`WebTransport.incomingUnidirectionalStreams`](https://developer.mozilla.org/en-US/docs/Web/API/WebTransport/incomingUnidirectionalStreams) for an example of how to get a `ReadableStream` of `WebTransportReceiveStream` objects.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebTransportReceiveStream. Licence: CC BY-SA 2.5, code examples CC0.
