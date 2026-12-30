# wave --- Read and write WAV files

**`wave`**

**Source code:** `Lib/wave.py`

--------------

The `wave` module provides a convenient interface to the Waveform Audio
"WAVE" (or "WAV") file format.

The module supports uncompressed PCM and IEEE floating-point WAV formats.

Changed in version 3.12

   Support for `WAVE_FORMAT_EXTENSIBLE` headers was added, provided that the
   extended format is `KSDATAFORMAT_SUBTYPE_PCM`.

Changed in version 3.15

   Support for reading and writing `WAVE_FORMAT_IEEE_FLOAT` files was added.

The `wave` module defines the following function and exception:

**`open(file, mode=None)`**

   If *file* is a string, a `path-like object` or a
   `bytes-like object` open the file by that name, otherwise treat it as
   a file-like object.  *mode* can be:

   `'rb'`
      Read only mode.

   `'wb'`
      Write only mode.

   Note that it does not allow read/write WAV files.

   A *mode* of `'rb'` returns a `Wave_read` object, while a *mode* of
   `'wb'` returns a `Wave_write` object.  If *mode* is omitted and a
   file-like object is passed as *file*, `file.mode` is used as the default
   value for *mode*.

   If you pass in a file-like object, the wave object will not close it when its
   `close()` method is called; it is the caller's responsibility to close
   the file object.

   The `.open` function may be used in a `with` statement.  When
   the `with` block completes, the `Wave_read.close` or
   `Wave_write.close` method is called.

   Changed in version 3.4
      Added support for unseekable files.

   Changed in version 3.15
      Added support for `path-like objects`
      and `bytes-like objects`.

**`Error`**

   An error raised when something is impossible because it violates the WAV
   specification or hits an implementation deficiency.

**`WAVE_FORMAT_PCM`**

   Format code for uncompressed PCM audio.

**`WAVE_FORMAT_IEEE_FLOAT`**

   Format code for IEEE floating-point audio.

   New in version 3.15

**`WAVE_FORMAT_EXTENSIBLE`**

   Format code for WAVE extensible headers.

   New in version 3.12

---
Source: Python documentation, https://docs.python.org/3/library/wave.html. Licence: PSF License 2, examples 0BSD.
