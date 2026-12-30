# logging --- Logging facility for Python: LoggerAdapter Objects

`LoggerAdapter` instances are used to conveniently pass contextual
information into logging calls. For a usage example, see the section on
`adding contextual information to your logging output`.

**`LoggerAdapter(logger, extra=None, merge_extra=False)`**

   Returns an instance of `LoggerAdapter` initialized with an
   underlying `Logger` instance, an optional dict-like object (*extra*),
   and an optional boolean (*merge_extra*) indicating whether or not
   the *extra* argument of individual log calls should be merged with
   the `LoggerAdapter` extra.
   The default behavior is to ignore the *extra* argument of individual log
   calls and only use the one of the `LoggerAdapter` instance

   **`process(msg, kwargs)`**

      Modifies the message and/or keyword arguments passed to a logging call in
      order to insert contextual information. This implementation takes the object
      passed as *extra* to the constructor and adds it to *kwargs* using key
      'extra'. The return value is a (*msg*, *kwargs*) tuple which has the
      (possibly modified) versions of the arguments passed in.

   **`manager`**

      Delegates to the underlying `manager` on *logger*.

   **`_log`**

      Delegates to the underlying `_log` method on *logger*.

   In addition to the above, `LoggerAdapter` supports the following
   methods of `Logger`: `Logger.debug`, `Logger.info`,
   `Logger.warning`, `Logger.error`, `Logger.exception`,
   `Logger.critical`, `Logger.log`, `Logger.isEnabledFor`,
   `Logger.getEffectiveLevel`, `Logger.setLevel` and
   `Logger.hasHandlers`. These methods have the same signatures as their
   counterparts in `Logger`, so you can use the two types of instances
   interchangeably.

   Changed in version 3.2

      The `Logger.isEnabledFor`, `Logger.getEffectiveLevel`,
      `Logger.setLevel` and `Logger.hasHandlers` methods were added
      to `LoggerAdapter`.  These methods delegate to the underlying logger.

   Changed in version 3.6

      Attribute `manager` and method `_log` were added, which
      delegate to the underlying logger and allow adapters to be nested.

   Changed in version 3.10

      The *extra* argument is now optional.

   Changed in version 3.13

      The *merge_extra* parameter was added.

---
Source: Python documentation, https://docs.python.org/3/library/logging.html. Licence: PSF License 2, examples 0BSD.
