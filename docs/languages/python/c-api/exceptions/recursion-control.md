# Exception Handling: Recursion Control

These two functions provide a way to perform safe recursive calls at the C
level, both in the core and in extension modules.  They are needed if the
recursive code does not necessarily invoke Python code (which tracks its
recursion depth automatically).
They are also not needed for *tp_call* implementations
because the `call protocol` takes care of recursion handling.

**`int Py_EnterRecursiveCall(const char *where)`**

   Marks a point where a recursive C-level call is about to be performed.

   The function then checks if the stack limit is reached.  If this is the
   case, a `RecursionError` is set and a nonzero value is returned.
   Otherwise, zero is returned.

   The check is based on the remaining C stack space of the current thread,
   not on a count of calls, so it is unaffected by
   `Py_SetRecursionLimit` and `sys.setrecursionlimit`.

   *where* should be a UTF-8 encoded string such as `" in instance check"` to
   be concatenated to the `RecursionError` message caused by the recursion
   depth limit.

   **See also:**
      The `PyUnstable_ThreadState_SetStackProtection` function.

   Changed in version 3.9
      This function is now also available in the `limited API`.

   Changed in version 3.14
      The check is based on the remaining C stack space.  Previously, a
      separate counter of C-level calls was used.

**`void Py_LeaveRecursiveCall(void)`**

   Ends a `Py_EnterRecursiveCall`.  Must be called once for each
   *successful* invocation of `Py_EnterRecursiveCall`.

   Changed in version 3.9
      This function is now also available in the `limited API`.

Properly implementing `PyTypeObject.tp_repr` for container types requires
special recursion handling.  In addition to protecting the stack,
`PyTypeObject.tp_repr` also needs to track objects to prevent cycles.  The
following two functions facilitate this functionality.  Effectively,
these are the C equivalent to `reprlib.recursive_repr`.

**`int Py_ReprEnter(PyObject *object)`**

   Called at the beginning of the `PyTypeObject.tp_repr` implementation to
   detect cycles.

   If the object has already been processed, the function returns a
   positive integer.  In that case the `PyTypeObject.tp_repr` implementation
   should return a string object indicating a cycle.  As examples,
   `dict` objects return `{...}` and `list` objects
   return `[...]`.

   The function will return a negative integer if the recursion limit
   is reached.  In that case the `PyTypeObject.tp_repr` implementation should
   typically return `NULL`.

   Otherwise, the function returns zero and the `PyTypeObject.tp_repr`
   implementation can continue normally.

**`void Py_ReprLeave(PyObject *object)`**

   Ends a `Py_ReprEnter`.  Must be called once for each
   invocation of `Py_ReprEnter` that returns zero.

**`int Py_GetRecursionLimit(void)`**

   Get the recursion limit for the current interpreter. It can be set with
   `Py_SetRecursionLimit`. The recursion limit prevents the
   Python interpreter stack from growing infinitely.

   This function cannot fail, and the caller must hold an
   `attached thread state`.

   **See also:**
      `sys.getrecursionlimit`

**`void Py_SetRecursionLimit(int new_limit)`**

   Set the recursion limit for the current interpreter.

   This function cannot fail, and the caller must hold an
   `attached thread state`.

   **See also:**
      `sys.setrecursionlimit`

---
Source: Python documentation, https://docs.python.org/3/c-api/exceptions.html. Licence: PSF License 2, examples 0BSD.
