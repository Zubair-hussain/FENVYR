# CompressionStream

The **`CompressionStream`** interface of the `Compression Streams API` compresses a stream of data. It implements the same shape as a `TransformStream`, allowing it to be used in `ReadableStream.pipeThrough()` and similar methods.

## Constructor

- `CompressionStream()`
  - : Creates a new `CompressionStream`.

## Instance properties

- `CompressionStream.readable` (read-only)
  - : Returns the `ReadableStream` instance controlled by this object.
- `CompressionStream.writable` (read-only)
  - : Returns the `WritableStream` instance controlled by this object.

## Examples

In this example a stream is compressed using gzip compression.

```js
const compressedReadableStream = inputReadableStream.pipeThrough(
  new CompressionStream("gzip"),
);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CompressionStream. Licence: CC BY-SA 2.5, code examples CC0.
