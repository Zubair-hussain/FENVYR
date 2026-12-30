# logging.handlers --- Logging handlers: MemoryHandler

The `MemoryHandler` class, located in the `logging.handlers` module,
supports buffering of logging records in memory, periodically flushing them to a
`target` handler. Flushing occurs whenever the buffer is full, or when an
event of a certain severity or greater is seen.

`MemoryHandler` is a subclass of the more general
`BufferingHandler`, which is an abstract class. This buffers logging
records in memory. Whenever each record is added to the buffer, a check is made
by calling `shouldFlush` to see if the buffer should be flushed.  If it
should, then `flush` is expected to do the flushing.

**`BufferingHandler(capacity)`**

   Initializes the handler with a buffer of the specified capacity. Here,
   *capacity* means the number of logging records buffered.

   **`emit(record)`**

      Append the record to the buffer. If `shouldFlush` returns true,
      call `flush` to process the buffer.

   **`flush()`**

      For a `BufferingHandler` instance, flushing means that it sets the
      buffer to an empty list. This method can be overwritten to implement more useful
      flushing behavior.

   **`shouldFlush(record)`**

      Return `True` if the buffer is up to capacity. This method can be
      overridden to implement custom flushing strategies.

**`MemoryHandler(capacity, flushLevel=ERROR, target=None, flushOnClose=True)`**

   Returns a new instance of the `MemoryHandler` class. The instance is
   initialized with a buffer size of *capacity* (number of records buffered).
   If *flushLevel* is not specified, `ERROR` is used. If no *target* is
   specified, the target will need to be set using `setTarget` before this
   handler does anything useful. If *flushOnClose* is specified as `False`,
   then the buffer is *not* flushed when the handler is closed. If not specified
   or specified as `True`, the previous behaviour of flushing the buffer will
   occur when the handler is closed.

   Changed in version 3.6
      The *flushOnClose* parameter was added.

   **`close()`**

      Calls `flush`, sets the target to `None` and clears the
      buffer.

   **`flush()`**

      For a `MemoryHandler` instance, flushing means just sending the buffered
      records to the target, if there is one. The buffer is also cleared when
      buffered records are sent to the target. Override if you want different behavior.

   **`setTarget(target)`**

      Sets the target handler for this handler.

   **`shouldFlush(record)`**

      Checks for buffer full or a record at the *flushLevel* or higher.

---
Source: Python documentation, https://docs.python.org/3/library/logging.handlers.html. Licence: PSF License 2, examples 0BSD.
