# Operating System Utilities: System Functions

These are utility functions that make functionality from the `sys` module
accessible to C code.  They all work with the current interpreter thread's
`sys` module's dict, which is contained in the internal thread state structure.

**`PyObject *PySys_GetAttr(PyObject *name)`**

   Get the attribute *name* of the `sys` module.
   Return a `strong reference`.
   Raise `RuntimeError` and return `NULL` if it does not exist or
   if the `sys` module cannot be found.

   If the non-existing object should not be treated as a failure, you can use
   `PySys_GetOptionalAttr` instead.

   New in version 3.15

**`PyObject *PySys_GetAttrString(const char *name)`**

   This is the same as `PySys_GetAttr`, but *name* is
   specified as a `const char*` UTF-8 encoded bytes string,
   rather than a `PyObject*`.

   If the non-existing object should not be treated as a failure, you can use
   `PySys_GetOptionalAttrString` instead.

   New in version 3.15

**`int PySys_GetOptionalAttr(PyObject *name, PyObject **result)`**

   Variant of `PySys_GetAttr` which doesn't raise
   exception if the object does not exist.

   * Set *\*result* to a new `strong reference` to the object and
     return `1` if the object exists.
   * Set *\*result* to `NULL` and return `0` without setting an exception
     if the object does not exist.
   * Set an exception, set *\*result* to `NULL`, and return `-1`,
     if an error occurred.

   New in version 3.15

**`int PySys_GetOptionalAttrString(const char *name, PyObject **result)`**

   This is the same as `PySys_GetOptionalAttr`, but *name* is
   specified as a `const char*` UTF-8 encoded bytes string,
   rather than a `PyObject*`.

   New in version 3.15

**`PyObject *PySys_GetObject(const char *name)`**

   Similar to `PySys_GetAttrString`, but return a `borrowed
   reference` and return `NULL` *without* setting exception on failure.

   Preserves exception that was set before the call.

**`int PySys_SetObject(const char *name, PyObject *v)`**

   Set *name* in the `sys` module to *v* unless *v* is `NULL`, in which
   case *name* is deleted from the sys module. Returns `0` on success, `-1`
   on error.

**`void PySys_WriteStdout(const char *format, ...)`**

   Write the output string described by *format* to `sys.stdout`.  No
   exceptions are raised, even if truncation occurs (see below).

   *format* should limit the total size of the formatted output string to
   1000 bytes or less -- after 1000 bytes, the output string is truncated.
   In particular, this means that no unrestricted "%s" formats should occur;
   these should be limited using "%.<N>s" where <N> is a decimal number
   calculated so that <N> plus the maximum size of other formatted text does not
   exceed 1000 bytes.  Also watch out for "%f", which can print hundreds of
   digits for very large numbers.

   If a problem occurs, or `sys.stdout` is unset, the formatted message
   is written to the real (C level) *stdout*.

**`void PySys_WriteStderr(const char *format, ...)`**

   As `PySys_WriteStdout`, but write to `sys.stderr` or *stderr*
   instead.

**`void PySys_FormatStdout(const char *format, ...)`**

   Function similar to PySys_WriteStdout() but format the message using
   `PyUnicode_FromFormatV` and don't truncate the message to an
   arbitrary length.

   New in version 3.2

**`void PySys_FormatStderr(const char *format, ...)`**

   As `PySys_FormatStdout`, but write to `sys.stderr` or *stderr*
   instead.

   New in version 3.2

**`PyObject *PySys_GetXOptions()`**

   Return the current dictionary of `-X` options, similarly to
   `sys._xoptions`.  On error, `NULL` is returned and an exception is
   set.

   New in version 3.2

**`int PySys_Audit(const char *event, const char *format, ...)`**

   Raise an auditing event with any active hooks. Return zero for success
   and non-zero with an exception set on failure.

   The *event* string argument must not be *NULL*.

   If any hooks have been added, *format* and other arguments will be used
   to construct a tuple to pass. Apart from `N`, the same format characters
   as used in `Py_BuildValue` are available. If the built value is not
   a tuple, it will be added into a single-element tuple.

   The `N` format option must not be used. It consumes a reference, but since
   there is no way to know whether arguments to this function will be consumed,
   using it may cause reference leaks.

   Note that `#` format characters should always be treated as
   `Py_ssize_t`, regardless of whether `PY_SSIZE_T_CLEAN` was defined.

   `sys.audit` performs the same function from Python code.

   See also `PySys_AuditTuple`.

   New in version 3.8

   Changed in version 3.8.2

      Require `Py_ssize_t` for `#` format characters. Previously, an
      unavoidable deprecation warning was raised.

**`int PySys_AuditTuple(const char *event, PyObject *args)`**

   Similar to `PySys_Audit`, but pass arguments as a Python object.
   *args* must be a `tuple`. To pass no arguments, *args* can be *NULL*.

   New in version 3.13

**`int PySys_AddAuditHook(Py_AuditHookFunction hook, void *userData)`**

   Append the callable *hook* to the list of active auditing hooks.
   Return zero on success
   and non-zero on failure. If the runtime has been initialized, also set an
   error on failure. Hooks added through this API are called for all
   interpreters created by the runtime.

   The *userData* pointer is passed into the hook function. Since hook
   functions may be called from different runtimes, this pointer should not
   refer directly to Python state.

   This function is safe to call before `Py_Initialize`. When called
   after runtime initialization, existing audit hooks are notified and may
   silently abort the operation by raising an error subclassed from
   `RuntimeError` (other errors will not be silenced).

   The hook function is always called with an `attached thread state` by
   the Python interpreter that raised the event.

   See `578` for a detailed description of auditing.  Functions in the
   runtime and standard library that raise events are listed in the
   `audit events table`.
   Details are in each function's documentation.

   **`int (*Py_AuditHookFunction) (const char *event, PyObject *args, void *userData)`**

      The type of the hook function.
      *event* is the C string event argument passed to `PySys_Audit` or
      `PySys_AuditTuple`.
      *args* is guaranteed to be a `PyTupleObject`.
      *userData* is the argument passed to PySys_AddAuditHook().

   New in version 3.8

   Changed in version 3.8.1

      Exceptions derived from `Exception` but not `RuntimeError`
      are no longer suppressed.

---
Source: Python documentation, https://docs.python.org/3/c-api/sys.html. Licence: PSF License 2, examples 0BSD.
