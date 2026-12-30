# select --- Waiting for I/O completion: Kqueue objects

**`kqueue.close()`**

   Close the control file descriptor of the kqueue object.

**`kqueue.closed`**

   `True` if the kqueue object is closed.

**`kqueue.fileno()`**

   Return the file descriptor number of the control fd.

**`kqueue.fromfd(fd)`**

   Create a kqueue object from a given file descriptor.

**`kqueue.control(changelist, max_events[, timeout]) -> eventlist`**

   Low level interface to kevent

   - changelist must be an iterable of kevent objects or `None`
   - max_events must be 0 or a positive integer
   - timeout in seconds (non-integers are possible); the default is `None`,
     to wait forever

   Changed in version 3.5
      The function is now retried with a recomputed timeout when interrupted by
      a signal, except if the signal handler raises an exception (see
      `475` for the rationale), instead of raising
      `InterruptedError`.

   Changed in version 3.15
      Accepts any real number as *timeout*, not only integer or float.

---
Source: Python documentation, https://docs.python.org/3/library/select.html. Licence: PSF License 2, examples 0BSD.
