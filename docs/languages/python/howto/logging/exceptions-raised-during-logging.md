# Logging guide: Exceptions raised during logging

The logging package is designed to swallow exceptions which occur while logging
in production. This is so that errors which occur while handling logging events
- such as logging misconfiguration, network or other similar errors - do not
cause the application using logging to terminate prematurely.

`SystemExit` and `KeyboardInterrupt` exceptions are never
swallowed. Other exceptions which occur during the `Handler.emit` method
of a `Handler` subclass are passed to its `Handler.handleError`
method.

The default implementation of `Handler.handleError` in `Handler`
checks to see if a module-level variable, `raiseExceptions`, is set. If
set, a traceback is printed to `sys.stderr`. If not set, the exception is
swallowed.

**Note:**
   The default value of `raiseExceptions` is `True`. This is
   because during development, you typically want to be notified of any
   exceptions that occur. It's advised that you set `raiseExceptions` to
   `False` for production usage.

---
Source: Python documentation, https://docs.python.org/3/howto/logging.html. Licence: PSF License 2, examples 0BSD.
