# ReadableByteStreamController

The **`ReadableByteStreamController`** interface of the [Streams API](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API) represents a controller for a [readable byte stream](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Using_readable_byte_streams).
It allows control of the state and internal queue of a `ReadableStream` with an underlying byte source, and enables efficient zero-copy transfer of data from the underlying source to a consumer when the stream's internal queue is empty.

An instance of this controller type is created if an `underlyingSource` object with the property `type="bytes"` is passed as an argument to the [`ReadableStream()` constructor](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStream/ReadableStream#type).
The `underlyingSource` object may also define [`start()`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStream/ReadableStream#start) and [`pull()`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStream/ReadableStream#pull) callback functions.
These are called with the controller as a parameter, in order to set up the underlying source, and request data when needed.

The underlying source uses the controller to supply data to the stream via its [`byobRequest`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableByteStreamController/byobRequest) property or [`enqueue()`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableByteStreamController/enqueue) method.
`byobRequest` is a `ReadableStreamBYOBRequest` object that represents a pending request from a consumer to make a zero-copy transfer of data direct to a consumer.
`byobRequest` must be used to copy data if it exists (do not use `enqueue()` in this case)!
If the underlying source needs to pass data to the stream and `byobRequest` is `null` then the source can call `enqueue()` to add the data to the stream's internal queues.

Note that the `byobRequest` is only created in "BYOB mode" when there is a request from a reader and the stream's internal queue is empty.
"BYOB mode" is enabled when using a `ReadableStreamBYOBReader` (typically constructed by calling `ReadableStream.getReader()` with the argument `{ mode: 'byob' }`).
It is also enabled when using a default reader and [`autoAllocateChunkSize`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStream/ReadableStream#autoallocatechunksize) is specified in the [`ReadableStream()` constructor](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStream/ReadableStream).

An underlying byte source can also use the controller to [`close()`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableByteStreamController/close) the stream when all the data has been sent and report errors from the underlying source using [`error()`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableByteStreamController/error).
The controller's [`desiredSize`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableByteStreamController/desiredSize) property is used to apply "backpressure", informing the underlying source of the size of the internal queue (small values indicate that the queue is filling up, hinting to the underlying source that it is desirable to pause or throttle the inflow).

Note that even though the controller is primarily used by the underlying byte source, there is no reason it cannot be stored used by other parts of the system to signal the stream.

## Constructor

None. `ReadableByteStreamController` instances are automatically created if an `underlyingSource` with the property `type="bytes"` is passed to the [`ReadableStream()` constructor](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStream/ReadableStream#type).

## Instance properties

- `ReadableByteStreamController.byobRequest` (read-only)
  - : Returns the current BYOB pull request, or `null` if there no outstanding request.
- `ReadableByteStreamController.desiredSize` (read-only)
  - : Returns the desired size required to fill the stream's internal queue.

## Instance methods

- `ReadableByteStreamController.close()`
  - : Closes the associated stream.
- `ReadableByteStreamController.enqueue()`
  - : Enqueues a given chunk in the associated stream.
- `ReadableByteStreamController.error()`
  - : Causes any future interactions with the associated stream to error.

## Examples

The controller is used by an underlying source to transfer or enqueue data, to signal that the stream has no more data (has closed) or has errored. It is also used to signal the underlying source from "upstream" of the desired data rate, using `desiredSize`.

The example in [Using readable byte streams](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Using_readable_byte_streams), in particular [Creating a readable socket push byte stream](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Using_readable_byte_streams#creating_a_readable_socket_push_byte_stream), show most of these cases.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ReadableByteStreamController. Licence: CC BY-SA 2.5, code examples CC0.
