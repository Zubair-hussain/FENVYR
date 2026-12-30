# Exception Handling: Printing and clearing

**`void PyErr_Clear()`**

   Clear the error indicator.  If the error indicator is not set, there is no
   effect.

**`void PyErr_PrintEx(int set_sys_last_vars)`**

   Print a standard traceback to `sys.stderr` and clear the error indicator.
   **Unless** the error is a `SystemExit`, in that case no traceback is
   printed and the Python process will exit with the error code specified by
   the `SystemExit` instance.

   Call this function **only** when the error indicator is set.  Otherwise it
   will cause a fatal error!

   If *set_sys_last_vars* is nonzero, the variable `sys.last_exc` is
   set to the printed exception. For backwards compatibility, the
   deprecated variables `sys.last_type`, `sys.last_value` and
   `sys.last_traceback` are also set to the type, value and traceback
   of this exception, respectively.

   Changed in version 3.12
      The setting of `sys.last_exc` was added.

**`void PyErr_Print()`**

   Alias for `PyErr_PrintEx(1)`.

**`void PyErr_WriteUnraisable(PyObject *obj)`**

   Call `sys.unraisablehook` using the current exception and *obj*
   argument.

   This utility function prints a warning message to `sys.stderr` when an
   exception has been set but it is impossible for the interpreter to actually
   raise the exception.  It is used, for example, when an exception occurs in an
   `object.__del__` method.

   The function is called with a single argument *obj* that identifies the context
   in which the unraisable exception occurred. If possible,
   the repr of *obj* will be printed in the warning message.
   If *obj* is `NULL`, only the traceback is printed.

   An exception must be set when calling this function.

   Changed in version 3.4
      Print a traceback. Print only traceback if *obj* is `NULL`.

   Changed in version 3.8
      Use `sys.unraisablehook`.

**`void PyErr_FormatUnraisable(const char *format, ...)`**

   Similar to `PyErr_WriteUnraisable`, but the *format* and subsequent
   parameters help format the warning message; they have the same meaning and
   values as in `PyUnicode_FromFormat`.
   `PyErr_WriteUnraisable(obj)` is roughly equivalent to
   `PyErr_FormatUnraisable("Exception ignored in: %R", obj)`.
   If *format* is `NULL`, only the traceback is printed.

   New in version 3.13

**`void PyErr_DisplayException(PyObject *exc)`**

   Print the standard traceback display of `exc` to `sys.stderr`, including
   chained exceptions and notes.

   New in version 3.12

**`void PyErr_Display(PyObject *unused, PyObject *value, PyObject *tb)`**

   Legacy variant of `PyErr_DisplayException`.

   Print the exception *value* with its traceback to `sys.stderr`.
   If *value* has no traceback set, *tb* is used as its traceback.
   The first argument is ignored.

   If `sys.stderr` is `None`, nothing is printed.
   If `sys.stderr` is not set, the exception is dumped to the
   C `stderr` stream instead.

   Deprecated since version 3.12
      Use `PyErr_DisplayException` instead.

---
Source: Python documentation, https://docs.python.org/3/c-api/exceptions.html. Licence: PSF License 2, examples 0BSD.
