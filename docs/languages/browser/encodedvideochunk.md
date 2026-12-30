# EncodedVideoChunk

The **`EncodedVideoChunk`** interface of the `WebCodecs API` represents a chunk of encoded video data.

## Constructor

- `EncodedVideoChunk()`
  - : Creates a new `EncodedVideoChunk` object.

## Instance properties

- `EncodedVideoChunk.type` (read-only)
  - : Returns a string indicating whether this chunk of data is a key chunk.
- `EncodedVideoChunk.timestamp` (read-only)
  - : Returns an integer representing the timestamp of the video in microseconds.
- `EncodedVideoChunk.duration` (read-only)
  - : Returns an integer representing the duration of the video in microseconds.
- `EncodedVideoChunk.byteLength` (read-only)
  - : Returns an integer representing the length of the video in bytes.

## Instance methods

- `EncodedVideoChunk.copyTo()`
  - : Copies the encoded video data.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/EncodedVideoChunk. Licence: CC BY-SA 2.5, code examples CC0.
