# ReadableStream: Instance methods

- `ReadableStream.cancel()`
  - : Returns a `Promise` that resolves when the stream is canceled. Calling this method signals a loss of interest in the stream by a consumer. The supplied `reason` argument will be given to the underlying source, which may or may not use it.
- `ReadableStream.getReader()`
  - : Creates a reader and locks the stream to it. While the stream is locked, no other reader can be acquired until this one is released.
- `ReadableStream.pipeThrough()`
  - : Provides a chainable way of piping the current stream through a transform stream or any other writable/readable pair.
- `ReadableStream.pipeTo()`
  - : Pipes the current ReadableStream to a given `WritableStream` and returns a `Promise` that fulfills when the piping process completes successfully, or rejects if any errors were encountered.
- `ReadableStream.tee()`
  - : The `tee` method [tees](https://streams.spec.whatwg.org/#tee-a-readable-stream) this readable stream, returning a two-element array containing the two resulting branches as new `ReadableStream` instances. Each of those streams receives the same incoming data.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ReadableStream. Licence: CC BY-SA 2.5, code examples CC0.
