# EncodedAudioChunk

The **`EncodedAudioChunk`** interface of the `WebCodecs API` represents a chunk of encoded audio data.

## Constructor

- `EncodedAudioChunk()`
  - : Creates a new `EncodedAudioChunk` object.

## Instance properties

- `EncodedAudioChunk.type` (read-only)
  - : Returns a string indicating whether this chunk of data is a key chunk.
- `EncodedAudioChunk.timestamp` (read-only)
  - : Returns an integer representing the timestamp of the audio in microseconds.
- `EncodedAudioChunk.duration` (read-only)
  - : Returns an integer representing the duration of the audio in microseconds.
- `EncodedAudioChunk.byteLength` (read-only)
  - : Returns an integer representing the length of the audio in bytes.

## Instance methods

- `EncodedAudioChunk.copyTo()`
  - : Copies the encoded audio data.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/EncodedAudioChunk. Licence: CC BY-SA 2.5, code examples CC0.
