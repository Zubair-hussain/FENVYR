# Event loop: Callback handles

**`Handle`**

   A callback wrapper object returned by `loop.call_soon`,
   `loop.call_soon_threadsafe`.

   **`get_context()`**

      Return the `contextvars.Context` object
      associated with the handle.

      New in version 3.12

   **`cancel()`**

      Cancel the callback.  If the callback has already been canceled
      or executed, this method has no effect.

   **`cancelled()`**

      Return `True` if the callback was cancelled.

      New in version 3.7

**`TimerHandle`**

   A callback wrapper object returned by `loop.call_later`,
   and `loop.call_at`.

   This class is a subclass of `Handle`.

   **`when()`**

      Return a scheduled callback time as `float` seconds.

      The time is an absolute timestamp, using the same time
      reference as `loop.time`.

      New in version 3.7

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-eventloop.html. Licence: PSF License 2, examples 0BSD.
