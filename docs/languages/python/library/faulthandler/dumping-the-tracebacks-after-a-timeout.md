# faulthandler --- Dump the Python traceback: Dumping the tracebacks after a timeout

**`dump_traceback_later(timeout, repeat=False, file=sys.stderr, exit=False, *, max_threads=100)`**

   Dump the tracebacks of all threads, after a timeout of *timeout* seconds, or
   every *timeout* seconds if *repeat* is `True`.  If *exit* is `True`, call
   `_exit` with status=1 after dumping the tracebacks.  (Note
   `_exit` exits the process immediately, which means it doesn't do any
   cleanup like flushing file buffers.) If the function is called twice, the new
   call replaces previous parameters and resets the timeout. The timer has a
   sub-second resolution. *max_threads* caps the number of threads dumped.

   The *file* must be kept open until the traceback is dumped or
   `cancel_dump_traceback_later` is called: see `issue with file
   descriptors`.

   This function is implemented using a watchdog thread.

   Changed in version 3.5
      Added support for passing file descriptor to this function.

   Changed in version 3.7
      This function is now always available.

   Changed in version 3.15
      Added the *max_threads* keyword argument.

**`cancel_dump_traceback_later()`**

   Cancel the last call to `dump_traceback_later`.

---
Source: Python documentation, https://docs.python.org/3/library/faulthandler.html. Licence: PSF License 2, examples 0BSD.
