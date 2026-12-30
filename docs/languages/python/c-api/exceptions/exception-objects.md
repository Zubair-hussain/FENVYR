# Exception Handling: Exception Objects

**`int PyExceptionInstance_Check(PyObject *op)`**

   Return true if *op* is an instance of `BaseException`, false
   otherwise. This function always succeeds.

**`PyExceptionInstance_Class(op)`**

   Equivalent to `Py_TYPE(op)`.

**`PyObject* PyException_GetTraceback(PyObject *ex)`**

   Return the traceback associated with the exception as a new reference, as
   accessible from Python through the `BaseException.__traceback__`
   attribute. If there is no
   traceback associated, this returns `NULL`.

**`int PyException_SetTraceback(PyObject *ex, PyObject *tb)`**

   Set the traceback associated with the exception to *tb*.  Use `Py_None` to
   clear it.

**`PyObject* PyException_GetContext(PyObject *ex)`**

   Return the context (another exception instance during whose handling *ex* was
   raised) associated with the exception as a new reference, as accessible from
   Python through the `BaseException.__context__` attribute.
   If there is no context associated, this returns `NULL`.

**`void PyException_SetContext(PyObject *ex, PyObject *ctx)`**

   Set the context associated with the exception to *ctx*.  Use `NULL` to clear
   it.  There is no type check to make sure that *ctx* is an exception instance.
   This "`steals`" a reference to *ctx*.

**`PyObject* PyException_GetCause(PyObject *ex)`**

   Return the cause (either an exception instance, or `None`,
   set by `raise ... from ...`) associated with the exception as a new
   reference, as accessible from Python through the
   `BaseException.__cause__` attribute.

**`void PyException_SetCause(PyObject *ex, PyObject *cause)`**

   Set the cause associated with the exception to *cause*.  Use `NULL` to clear
   it.  There is no type check to make sure that *cause* is either an exception
   instance or `None`.
   This "`steals`" a reference to *cause*.

   The `BaseException.__suppress_context__` attribute is implicitly set
   to `True` by this function.

**`PyObject* PyException_GetArgs(PyObject *ex)`**

   Return `BaseException.args` of exception *ex*.

**`void PyException_SetArgs(PyObject *ex, PyObject *args)`**

   Set `BaseException.args` of exception *ex* to *args*.

**`PyObject* PyUnstable_Exc_PrepReraiseStar(PyObject *orig, PyObject *excs)`**

   Implement part of the interpreter's implementation of `except*`.
   *orig* is the original exception that was caught, and *excs* is the list of
   the exceptions that need to be raised. This list contains the unhandled
   part of *orig*, if any, as well as the exceptions that were raised from the
   `except*` clauses (so they have a different traceback from *orig*) and
   those that were reraised (and have the same traceback as *orig*).
   Return the `ExceptionGroup` that needs to be reraised in the end, or
   `None` if there is nothing to reraise.

   New in version 3.12

---
Source: Python documentation, https://docs.python.org/3/c-api/exceptions.html. Licence: PSF License 2, examples 0BSD.
