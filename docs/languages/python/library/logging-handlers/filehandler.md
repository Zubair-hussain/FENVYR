# logging.handlers --- Logging handlers: FileHandler

The `FileHandler` class, located in the core `logging` package,
sends logging output to a disk file.  It inherits the output functionality from
`StreamHandler`.

**`FileHandler(filename, mode='a', encoding=None, delay=False, errors=None)`**

   Returns a new instance of the `FileHandler` class. The specified file is
   opened and used as the stream for logging. If *mode* is not specified,
   `'a'` is used.  If *encoding* is not `None`, it is used to open the file
   with that encoding.  If *delay* is true, then file opening is deferred until the
   first call to `emit`. By default, the file grows indefinitely. If
   *errors* is specified, it's used to determine how encoding errors are handled.

   Changed in version 3.6
      As well as string values, `pathlib.Path` objects are also accepted
      for the *filename* argument.

   Changed in version 3.9
      The *errors* parameter was added.

   **`close()`**

      Closes the file.

   **`emit(record)`**

      Outputs the record to the file.

      Note that if the file was closed due to logging shutdown at exit and the file
      mode is 'w', the record will not be emitted (see `42378`).

---
Source: Python documentation, https://docs.python.org/3/library/logging.handlers.html. Licence: PSF License 2, examples 0BSD.
