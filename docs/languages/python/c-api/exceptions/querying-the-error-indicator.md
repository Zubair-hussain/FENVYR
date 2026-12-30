# Exception Handling: Querying the error indicator

**`PyObject* PyErr_Occurred()`**

   Test whether the error indicator is set.  If set, return the exception *type*
   (the first argument to the last call to one of the `PyErr_Set*`
   functions or to `PyErr_Restore`).  If not set, return `NULL`.  You do not
   own a reference to the return value, so you do not need to `Py_DECREF`
   it.

   The caller must have an `attached thread state`.

   **Note:**

      Do not compare the return value to a specific exception; use
      `PyErr_ExceptionMatches` instead, shown below.  (The comparison could
      easily fail since the exception may be an instance instead of a class, in the
      case of a class exception, or it may be a subclass of the expected exception.)

**`int PyErr_ExceptionMatches(PyObject *exc)`**

   Equivalent to `PyErr_GivenExceptionMatches(PyErr_Occurred(), exc)`.  This
   should only be called when an exception is actually set; a memory access
   violation will occur if no exception has been raised.

**`int PyErr_GivenExceptionMatches(PyObject *given, PyObject *exc)`**

   Return true if the *given* exception matches the exception type in *exc*.  If
   *exc* is a class object, this also returns true when *given* is an instance
   of a subclass.  If *exc* is a tuple, all exception types in the tuple (and
   recursively in subtuples) are searched for a match.

**`PyObject *PyErr_GetRaisedException(void)`**

   Return the exception currently being raised, clearing the error indicator at
   the same time. Return `NULL` if the error indicator is not set.

   This function is used by code that needs to catch exceptions,
   or code that needs to save and restore the error indicator temporarily.

   For example:

```python
{
   PyObject *exc = PyErr_GetRaisedException();

   /* ... code that might produce other errors ... */

   PyErr_SetRaisedException(exc);
}
```

   **See also:** `PyErr_GetHandledException`,
                to save the exception currently being handled.

   New in version 3.12

**`void PyErr_SetRaisedException(PyObject *exc)`**

   Set *exc* as the exception currently being raised,
   clearing the existing exception if one is set.  If *exc* is `NULL`,
   just clear the existing exception.

   *exc* must be a valid exception or `NULL`.

   This call "`steals`" a reference to *exc*.

   New in version 3.12

**`void PyErr_Fetch(PyObject **ptype, PyObject **pvalue, PyObject **ptraceback)`**

   Deprecated since version 3.12

      Use `PyErr_GetRaisedException` instead.

   Retrieve the error indicator into three variables whose addresses are passed.
   If the error indicator is not set, set all three variables to `NULL`.  If it is
   set, it will be cleared and you own a reference to each object retrieved.  The
   value and traceback object may be `NULL` even when the type object is not.

   **Note:**

      This function is normally only used by legacy code that needs to catch
      exceptions or save and restore the error indicator temporarily.

      For example:

```python
{
   PyObject *type, *value, *traceback;
   PyErr_Fetch(&type, &value, &traceback);

   /* ... code that might produce other errors ... */

   PyErr_Restore(type, value, traceback);
}
```

**`void PyErr_Restore(PyObject *type, PyObject *value, PyObject *traceback)`**

   Deprecated since version 3.12

      Use `PyErr_SetRaisedException` instead.

   Set the error indicator from the three objects,
   *type*, *value*, and *traceback*,
   clearing the existing exception if one is set.
   If the objects are `NULL`, the error
   indicator is cleared.  Do not pass a `NULL` type and non-`NULL` value or
   traceback.  The exception type should be a class.  Do not pass an invalid
   exception type or value. (Violating these rules will cause subtle problems
   later.)  This call takes away a reference to each object: you must own a
   reference to each object before the call and after the call you no longer own
   these references.  (If you don't understand this, don't use this function.  I
   warned you.)

   **Note:**

      This function is normally only used by legacy code that needs to
      save and restore the error indicator temporarily.
      Use `PyErr_Fetch` to save the current error indicator.

**`void PyErr_NormalizeException(PyObject **exc, PyObject **val, PyObject **tb)`**

   Deprecated since version 3.12

      Use `PyErr_GetRaisedException` instead,
      to avoid any possible de-normalization.

   Under certain circumstances, the values returned by `PyErr_Fetch` below
   can be "unnormalized", meaning that `*exc` is a class object but `*val` is
   not an instance of the  same class.  This function can be used to instantiate
   the class in that case.  If the values are already normalized, nothing happens.
   The delayed normalization is implemented to improve performance.

   **Note:**

      This function *does not* implicitly set the
      `BaseException.__traceback__`
      attribute on the exception value. If setting the traceback
      appropriately is desired, the following additional snippet is needed:

```python
if (tb != NULL) {
  PyException_SetTraceback(val, tb);
}
```

**`PyObject* PyErr_GetHandledException(void)`**

   Retrieve the active exception instance, as would be returned by `sys.exception`.
   This refers to an exception that was *already caught*, not to an exception that was
   freshly raised. Returns a new reference to the exception or `NULL`.
   Does not modify the interpreter's exception state.

   **Note:**

      This function is not normally used by code that wants to handle exceptions.
      Rather, it can be used when code needs to save and restore the exception
      state temporarily.  Use `PyErr_SetHandledException` to restore or
      clear the exception state.

   New in version 3.11

**`void PyErr_SetHandledException(PyObject *exc)`**

   Set the active exception, as known from `sys.exception()`.  This refers
   to an exception that was *already caught*, not to an exception that was
   freshly raised.
   To clear the exception state, pass `NULL`.

   **Note:**

      This function is not normally used by code that wants to handle exceptions.
      Rather, it can be used when code needs to save and restore the exception
      state temporarily.  Use `PyErr_GetHandledException` to get the exception
      state.

   New in version 3.11

**`void PyErr_GetExcInfo(PyObject **ptype, PyObject **pvalue, PyObject **ptraceback)`**

   Retrieve the old-style representation of the exception info, as known from
   `sys.exc_info`.  This refers to an exception that was *already caught*,
   not to an exception that was freshly raised.  Returns new references for the
   three objects, any of which may be `NULL`.  Does not modify the exception
   info state.  This function is kept for backwards compatibility. Prefer using
   `PyErr_GetHandledException`.

   **Note:**

      This function is not normally used by code that wants to handle exceptions.
      Rather, it can be used when code needs to save and restore the exception
      state temporarily.  Use `PyErr_SetExcInfo` to restore or clear the
      exception state.

   New in version 3.3

**`void PyErr_SetExcInfo(PyObject *type, PyObject *value, PyObject *traceback)`**

   Set the exception info, as known from `sys.exc_info()`.  This refers
   to an exception that was *already caught*, not to an exception that was
   freshly raised.  This function "`steals`" the references
   of the arguments.
   To clear the exception state, pass `NULL` for all three arguments.
   This function is kept for backwards compatibility. Prefer using
   `PyErr_SetHandledException`.

   **Note:**

      This function is not normally used by code that wants to handle exceptions.
      Rather, it can be used when code needs to save and restore the exception
      state temporarily.  Use `PyErr_GetExcInfo` to read the exception
      state.

   New in version 3.3

   Changed in version 3.11
      The `type` and `traceback` arguments are no longer used and
      can be NULL. The interpreter now derives them from the exception
      instance (the `value` argument). The function still
      "`steals`" references of all three arguments.

---
Source: Python documentation, https://docs.python.org/3/c-api/exceptions.html. Licence: PSF License 2, examples 0BSD.
