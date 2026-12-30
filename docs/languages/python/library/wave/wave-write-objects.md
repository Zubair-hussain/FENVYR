# wave --- Read and write WAV files: Wave_write Objects

**`Wave_write`**

   Write a WAV file.

   Wave_write objects, as returned by `.open`.

   For seekable output streams, the `wave` header will automatically be updated
   to reflect the number of frames actually written.  For unseekable streams, the
   *nframes* value must be accurate when the first frame data is written.  An
   accurate *nframes* value can be achieved either by calling
   `setnframes` or `setparams` with the number
   of frames that will be written before `close` is called and
   then using `writeframesraw` to write the frame data, or by
   calling `writeframes` with all of the frame data to be
   written.  In the latter case `writeframes` will calculate
   the number of frames in the data and set *nframes* accordingly before writing
   the frame data.

   Changed in version 3.4
      Added support for unseekable files.

   Wave_write objects have the following methods:

   **`close()`**

      Make sure *nframes* is correct, and close the file if it was opened by
      `wave`.  This method is called upon object collection.  It will raise
      an exception if the output stream is not seekable and *nframes* does not
      match the number of frames actually written.

   **`setnchannels(n)`**

      Set the number of channels.

   **`getnchannels()`**

      Return the number of channels.

   **`setsampwidth(n)`**

      Set the sample width to *n* bytes.

      For `WAVE_FORMAT_IEEE_FLOAT`, only 4-byte (32-bit) and
      8-byte (64-bit) sample widths are supported.

   **`getsampwidth()`**

      Return the sample width in bytes.

   **`setframerate(n)`**

      Set the frame rate to *n*.

      Changed in version 3.2
         A non-integral input to this method is rounded to the nearest
         integer.

   **`getframerate()`**

      Return the frame rate.

   **`setnframes(n)`**

      Set the number of frames to *n*.  This will be changed later if the number
      of frames actually written is different (this update attempt will
      raise an error if the output stream is not seekable).

   **`getnframes()`**

      Return the number of audio frames written so far.

   **`setcomptype(type, name)`**

      Set the compression type and description. At the moment, only compression type
      `NONE` is supported, meaning no compression.

   **`getcomptype()`**

      Return the compression type (`'NONE'`).

   **`getcompname()`**

      Return the human-readable compression type name.

   **`setformat(format)`**

      Set the frame format code.

      Supported values are `WAVE_FORMAT_PCM` and
      `WAVE_FORMAT_IEEE_FLOAT`.

      When setting `WAVE_FORMAT_IEEE_FLOAT`, the sample width must be
      4 or 8 bytes.

      New in version 3.15

   **`getformat()`**

      Return the current frame format code.

      New in version 3.15

   **`setparams(tuple)`**

      The *tuple* should be
      `(nchannels, sampwidth, framerate, nframes, comptype, compname, format)`,
      with values valid for the `set*()` methods. Sets all parameters.

      For backwards compatibility, a 6-item tuple without *format* is also
      accepted and defaults to `WAVE_FORMAT_PCM`.

      For `format=WAVE_FORMAT_IEEE_FLOAT`, *sampwidth* must be 4 or 8.

      Changed in version 3.15
         Added optional item *format* to the *tuple*.

   **`getparams()`**

      Return a `collections.namedtuple`
      `(nchannels, sampwidth, framerate, nframes, comptype, compname)`
      containing the current output parameters.

   **`tell()`**

      Return current position in the file, with the same disclaimer for the
      `Wave_read.tell` and `Wave_read.setpos` methods.

   **`writeframesraw(data)`**

      Write audio frames, without correcting *nframes*.

      Changed in version 3.4
         Any `bytes-like object` is now accepted.

   **`writeframes(data)`**

      Write audio frames and make sure *nframes* is correct.  It will raise an
      error if the output stream is not seekable and the total number of frames
      that have been written after *data* has been written does not match the
      previously set value for *nframes*.

      Changed in version 3.4
         Any `bytes-like object` is now accepted.

      Note that it is invalid to set any parameters after calling `writeframes`
      or `writeframesraw`, and any attempt to do so will raise
      `wave.Error`.

      For `WAVE_FORMAT_IEEE_FLOAT` output, a `fact` chunk is written as
      required by the WAVE specification for non-PCM formats.

---
Source: Python documentation, https://docs.python.org/3/library/wave.html. Licence: PSF License 2, examples 0BSD.
