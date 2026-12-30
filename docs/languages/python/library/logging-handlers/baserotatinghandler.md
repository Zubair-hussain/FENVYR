# logging.handlers --- Logging handlers: BaseRotatingHandler

The `BaseRotatingHandler` class, located in the `logging.handlers`
module, is the base class for the rotating file handlers,
`RotatingFileHandler` and `TimedRotatingFileHandler`. You should
not need to instantiate this class, but it has attributes and methods you may
need to override.

**`BaseRotatingHandler(filename, mode, encoding=None, delay=False, errors=None)`**

   The parameters are as for `FileHandler`. The attributes are:

   **`namer`**

      If this attribute is set to a callable, the `rotation_filename`
      method delegates to this callable. The parameters passed to the callable
      are those passed to `rotation_filename`.

      **Note:** The namer function is called quite a few times during rollover,
         so it should be as simple and as fast as possible. It should also
         return the same output every time for a given input, otherwise the
         rollover behaviour may not work as expected.

         It's also worth noting that care should be taken when using a namer to
         preserve certain attributes in the filename which are used during rotation.
         For example, `RotatingFileHandler` expects to have a set of log files
         whose names contain successive integers, so that rotation works as expected,
         and `TimedRotatingFileHandler` deletes old log files (based on the
         `backupCount` parameter passed to the handler's initializer) by determining
         the oldest files to delete. For this to happen, the filenames should be
         sortable using the date/time portion of the filename, and a namer needs to
         respect this. (If a namer is wanted that doesn't respect this scheme, it will
         need to be used in a subclass of `TimedRotatingFileHandler` which
         overrides the `TimedRotatingFileHandler.getFilesToDelete` method to
         fit in with the custom naming scheme.)

      New in version 3.3

   **`BaseRotatingHandler.rotator`**

      If this attribute is set to a callable, the `rotate` method
      delegates to this callable.  The parameters passed to the callable are
      those passed to `rotate`.

      New in version 3.3

   **`BaseRotatingHandler.rotation_filename(default_name)`**

      Modify the filename of a log file when rotating.

      This is provided so that a custom filename can be provided.

      The default implementation calls the 'namer' attribute of the handler,
      if it's callable, passing the default name to it. If the attribute isn't
      callable (the default is `None`), the name is returned unchanged.

      :param default_name: The default name for the log file.

      New in version 3.3

   **`BaseRotatingHandler.rotate(source, dest)`**

      When rotating, rotate the current log.

      The default implementation calls the 'rotator' attribute of the handler,
      if it's callable, passing the source and dest arguments to it. If the
      attribute isn't callable (the default is `None`), the source is simply
      renamed to the destination.

      :param source: The source filename. This is normally the base
                     filename, e.g. 'test.log'.
      :param dest:   The destination filename. This is normally
                     what the source is rotated to, e.g. 'test.log.1'.

      New in version 3.3

The reason the attributes exist is to save you having to subclass - you can use
the same callables for instances of `RotatingFileHandler` and
`TimedRotatingFileHandler`. If either the namer or rotator callable
raises an exception, this will be handled in the same way as any other
exception during an `emit` call, i.e. via the `handleError` method
of the handler.

If you need to make more significant changes to rotation processing, you can
override the methods.

For an example, see `cookbook-rotator-namer`.

---
Source: Python documentation, https://docs.python.org/3/library/logging.handlers.html. Licence: PSF License 2, examples 0BSD.
