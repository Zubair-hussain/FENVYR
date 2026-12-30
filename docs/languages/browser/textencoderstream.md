# TextEncoderStream

The **`TextEncoderStream`** interface of the `Encoding API` converts a stream of strings into bytes in the UTF-8 encoding. It is the streaming equivalent of `TextEncoder`.
It implements the same shape as a `TransformStream`, allowing it to be used in `ReadableStream.pipeThrough()` and similar methods.

## Constructor

- `TextEncoderStream()`
  - : Creates a new `TextEncoderStream` object.

## Instance properties

- `TextEncoderStream.encoding` (read-only)
  - : Always returns `"utf-8"`.
- `TextEncoderStream.readable` (read-only)
  - : Returns the `ReadableStream` instance controlled by this object.
- `TextEncoderStream.writable` (read-only)
  - : Returns the `WritableStream` instance controlled by this object.

## Examples

[Examples of streaming structured data and HTML](https://streams.spec.whatwg.org/demos/)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/TextEncoderStream. Licence: CC BY-SA 2.5, code examples CC0.
