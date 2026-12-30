# wave --- Read and write WAV files: Wave_read Objects

**`Wave_read`**

   Read a WAV file.

   Wave_read objects, as returned by `.open`, have the following methods:

   **`close()`**

      Close the stream if it was opened by `wave`, and make the instance
      unusable.  This is called automatically on object collection.

   **`getnchannels()`**

      Returns number of audio channels (`1` for mono, `2` for stereo).

   **`getsampwidth()`**

      Returns sample width in bytes.

   **`getframerate()`**

      Returns sampling frequency.

   **`getnframes()`**

      Returns number of audio frames.

   **`getformat()`**

      Returns the frame format code.

      This is one of `WAVE_FORMAT_PCM`,
      `WAVE_FORMAT_IEEE_FLOAT`, or `WAVE_FORMAT_EXTENSIBLE`.

      New in version 3.15

   **`getcomptype()`**

      Returns compression type (`'NONE'` is the only supported type).

   **`getcompname()`**

      Human-readable version of `getcomptype`. Usually `'not compressed'`
      parallels `'NONE'`.

   **`getparams()`**

      Returns a `collections.namedtuple` ``(nchannels, sampwidth,
      framerate, nframes, comptype, compname)``, equivalent to output
      of the `get*()` methods.

   **`readframes(n)`**

      Reads and returns at most *n* frames of audio, as a `bytes` object.

   **`rewind()`**

      Rewind the file pointer to the beginning of the audio stream.

   The following two methods define a term "position" which is compatible between
   them, and is otherwise implementation dependent.

   **`setpos(pos)`**

      Set the file pointer to the specified position.

   **`tell()`**

      Return current file pointer position.

---
Source: Python documentation, https://docs.python.org/3/library/wave.html. Licence: PSF License 2, examples 0BSD.
