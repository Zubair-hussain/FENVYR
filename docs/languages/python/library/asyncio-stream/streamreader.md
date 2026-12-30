# Streams: StreamReader

**`StreamReader`**

   Represents a reader object that provides APIs to read data
   from the IO stream. As an `asynchronous iterable`, the
   object supports the `async for` statement.

   It is not recommended to instantiate *StreamReader* objects
   directly; use `open_connection` and `start_server`
   instead.

   **`feed_eof()`**

      Acknowledge the EOF.

   **`read(n=-1)`**

      Read up to *n* bytes from the stream.

      If *n* is not provided or set to `-1`,
      read until EOF, then return all read `bytes`.
      If EOF was received and the internal buffer is empty,
      return an empty `bytes` object.

      If *n* is `0`, return an empty `bytes` object immediately.

      If *n* is positive, return at most *n* available `bytes`
      as soon as at least 1 byte is available in the internal buffer.
      If EOF is received before any byte is read, return an empty
      `bytes` object.

   **`readline()`**

      Read one line, where "line" is a sequence of bytes
      ending with `\n`.

      If EOF is received and `\n` was not found, the method
      returns partially read data.

      If EOF is received and the internal buffer is empty,
      return an empty `bytes` object.

      If the line is longer than the configured stream limit, a
      `ValueError` is raised.  In that case the line is removed
      from the internal buffer, or the whole buffer is cleared if
      `\n` was not found yet.

   **`readexactly(n)`**

      Read exactly *n* bytes.

      Raise an `IncompleteReadError` if EOF is reached before *n*
      can be read.  Use the `IncompleteReadError.partial`
      attribute to get the partially read data.

   **`readuntil(separator=b'\n')`**

      Read data from the stream until *separator* is found.

      On success, the data and separator will be removed from the
      internal buffer (consumed). Returned data will include the
      separator at the end.

      If the amount of data read exceeds the configured stream limit, a
      `LimitOverrunError` exception is raised, and the data
      is left in the internal buffer and can be read again.

      If EOF is reached before the complete separator is found,
      an `IncompleteReadError` exception is raised, and the internal
      buffer is reset.  The `IncompleteReadError.partial` attribute
      may contain a portion of the separator.

      The *separator* may also be a tuple of separators. In this
      case the return value will be the shortest possible that has any
      separator as the suffix. For the purposes of `LimitOverrunError`,
      the shortest possible separator is considered to be the one that
      matched.

      New in version 3.5.2

      Changed in version 3.13

         The *separator* parameter may now be a `tuple` of
         separators.

   **`at_eof()`**

      Return `True` if the buffer is empty and `feed_eof`
      was called.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-stream.html. Licence: PSF License 2, examples 0BSD.
