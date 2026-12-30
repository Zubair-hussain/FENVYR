# ReadableStreamBYOBRequest

The **`ReadableStreamBYOBRequest`** interface of the [Streams API](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API) represents a "pull request" for data from an underlying source that will be made as a zero-copy transfer to a consumer (bypassing the stream's internal queues).

`ReadableStreamBYOBRequest` objects are created in "BYOB mode" when a consumer makes a request for data and the stream's internal queue is _empty_.
(The stream will resolve the consumer's request directly if it already has buffered data).
An underlying byte source can access active BYOB requests through its controller's `ReadableByteStreamController.byobRequest` property, which will be set to `null` if there is no outstanding request.

An underlying source that supports "BYOB mode" should check for `ReadableByteStreamController.byobRequest` and must use it for transferring data, if present.
If data arrives from the underlying source when `ReadableByteStreamController.byobRequest` is `null`, it can be queued using `ReadableByteStreamController.enqueue()`.
This might happen when an underlying push source receives new data when the stream's internal buffers are not empty.

An underlying source uses the request by writing data to the BYOB request's [`view`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStreamBYOBRequest/view) and then calling [`respond()`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStreamBYOBRequest/respond), or by calling [`respondWithNewView()`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStreamBYOBRequest/respondWithNewView) and passing a new view as an argument.
Note that the "new view" must actually be a view over the _same_ buffer as the original `view`, starting at the same offset.
This might be used to return a shorter buffer if the underlying source is unable to fill the entire original view.

Note that a `ReadableByteStreamController` is only created for underlying sources when `type="bytes"` is specified for the source in the [`ReadableStream()` constructor](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStream/ReadableStream#type).
"BYOB mode" is enabled when either [`autoAllocateChunkSize`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStream/ReadableStream#autoallocatechunksize) is specified in the [`ReadableController()` constructor](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStream/ReadableStream#autoallocatechunksize) or when using a `ReadableStreamBYOBReader` (typically constructed by calling `ReadableStream.getReader()` with the argument `{ mode: 'byob' }`).

## Constructor

None. `ReadableStreamBYOBRequest` instance is created automatically by `ReadableByteStreamController` as needed.

## Instance properties

- `ReadableStreamBYOBRequest.view` (read-only)
  - : Returns the current view.
    This is a view on a buffer that will be transferred to the consumer when `ReadableStreamBYOBRequest.respond()` is called.

## Instance methods

- `ReadableStreamBYOBRequest.respond()`
  - : Signals the associated readable byte stream that the specified number of bytes were written into the current [`view`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStreamBYOBRequest/view), which then causes the pending request from the consumer to be resolved.
    Note that after this method is called the `view` is transferred and no longer modifiable.
- `ReadableStreamBYOBRequest.respondWithNewView()`
  - : Signals to the associated readable byte stream view passed as an argument should be transferred to the consumer of the readable byte stream.
    This new view must use the same buffer as the original [`view`](https://developer.mozilla.org/en-US/docs/Web/API/ReadableStreamBYOBRequest/view), start at the same offset, and be the same length or shorter.
    Note that after this method is called the `view` is transferred and no longer modifiable.

## Examples

The following code is taken from the live example in [Using readable byte streams > Creating a readable socket push byte stream](https://developer.mozilla.org/en-US/docs/Web/API/Streams_API/Using_readable_byte_streams#creating_a_readable_socket_push_byte_stream).

A push underlying byte source with data to transfer should first check that `controller.byobRequest` is non-`null`. Pul
A pull underlying byte source would only need this check if auto chunk allocation was not enabled and it was used with a default reader.

```js
if (controller.byobRequest) {
  /* code to transfer data */
}
```

There are two ways to read data into a `ReadableStreamBYOBRequest` and then transfer it.
The first is to write the data into the `ReadableStreamBYOBRequest.view` property and then call `ReadableStreamBYOBRequest.respond()` to indicate the amount of data to be transferred.
After the operation the `byobRequest.view` is detached and the request should be discarded.

The code below shows this case using a hypothetical `readInto()` method to copy data into the view:

```js
const v = controller.byobRequest.view;
bytesRead = socket.readInto(v.buffer, v.byteOffset, v.byteLength);
controller.byobRequest.respond(bytesRead);
```

The other approach is to call `ReadableStreamBYOBRequest.respondWithNewView()` passing your own view on the same underlying backing data.
Note that this just another way of specifying the range of the underlying buffer/memory backing that is actually transferred.
The `respondWithNewView` equivalent to the code above would be:

```js
const v = controller.byobRequest.view;
bytesRead = socket.readInto(v.buffer, v.byteOffset, v.byteLength);
const newView = new Uint8Array(v.buffer, v.byteOffset, bytesRead);
controller.byobRequest.respondWithNewView(newView);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ReadableStreamBYOBRequest. Licence: CC BY-SA 2.5, code examples CC0.
