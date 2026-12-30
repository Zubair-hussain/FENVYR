# Code Objects

Code objects are a low-level detail of the CPython implementation.
Each one represents a chunk of executable code that hasn't yet been
bound into a function.

**`PyCodeObject`**

   The C structure of the objects used to describe code objects.  The
   fields of this type are subject to change at any time.

**`PyTypeObject PyCode_Type`**

   This is an instance of `PyTypeObject` representing the Python
   `code object`.

**`int PyCode_Check(PyObject *co)`**

   Return true if *co* is a `code object`.
   This function always succeeds.

**`Py_ssize_t PyCode_GetNumFree(PyCodeObject *co)`**

   Return the number of `free (closure) variables`
   in a code object.

**`int PyUnstable_Code_GetFirstFree(PyCodeObject *co)`**

   Return the position of the first `free (closure) variable`
   in a code object.

   Changed in version 3.13

      Renamed from `PyCode_GetFirstFree` as part of `unstable-c-api`.
      The old name is deprecated, but will remain available until the
      signature changes again.

**`PyObject* PyUnstable_Code_GetLocalPlusNames(PyCodeObject *co)`**

   Return a `strong reference` to a tuple of names of the local, cell and
   free variables of a code object. The names are in the same order as the
   values returned by `PyUnstable_InterpreterFrame_GetLocal`.

   New in version 3.16

**`PyCodeObject* PyUnstable_Code_New(int argcount, int kwonlyargcount, int nlocals, int stacksize, int flags, PyObject *code, PyObject *consts, PyObject *names, PyObject *varnames, PyObject *freevars, PyObject *cellvars, PyObject *filename, PyObject *name, PyObject *qualname, int firstlineno, PyObject *linetable, PyObject *exceptiontable)`**

   Return a new code object.  If you need a dummy code object to create a frame,
   use `PyCode_NewEmpty` instead.

   Since the definition of the bytecode changes often, calling
   `PyUnstable_Code_New` directly can bind you to a precise Python version.

   The many arguments of this function are inter-dependent in complex
   ways, meaning that subtle changes to values are likely to result in incorrect
   execution or VM crashes. Use this function only with extreme care.

   Changed in version 3.11
      Added `qualname` and `exceptiontable` parameters.

   Changed in version 3.12

      Renamed from `PyCode_New` as part of `unstable-c-api`.
      The old name is deprecated, but will remain available until the
      signature changes again.

**`PyCodeObject* PyCode_NewWithPosOnlyArgs(...)`**

**`PyCodeObject* PyUnstable_Code_NewWithPosOnlyArgs(int argcount, int posonlyargcount, int kwonlyargcount, int nlocals, int stacksize, int flags, PyObject *code, PyObject *consts, PyObject *names, PyObject *varnames, PyObject *freevars, PyObject *cellvars, PyObject *filename, PyObject *name, PyObject *qualname, int firstlineno, PyObject *linetable, PyObject *exceptiontable)`**

   Similar to `PyUnstable_Code_New`, but with an extra "posonlyargcount" for positional-only arguments.
   The same caveats that apply to `PyUnstable_Code_New` also apply to this function.

   New in version 3.8 as `PyCode_NewWithPosOnlyArgs`

   Changed in version 3.11
      Added `qualname` and  `exceptiontable` parameters.

   Changed in version 3.12

      Renamed to `PyUnstable_Code_NewWithPosOnlyArgs`.
      The old name is deprecated, but will remain available until the
      signature changes again.

**`PyCodeObject* PyCode_NewEmpty(const char *filename, const char *funcname, int firstlineno)`**

   Return a new empty code object with the specified filename,
   function name, and first line number. The resulting code
   object will raise an `Exception` if executed.

**`int PyCode_Addr2Line(PyCodeObject *co, int byte_offset)`**

    Return the line number of the instruction that occurs on or before
    `byte_offset` and ends after it.  This may be `O(N)` in the number of
    instructions in the code object, so it is not performant for iterating over
    all the line numbers in a code object.

    If you just need the line number of a frame, use `PyFrame_GetLineNumber` instead.

**`int PyCode_Addr2Location(PyObject *co, int byte_offset, int *start_line, int *start_column, int *end_line, int *end_column)`**

   Sets the passed `int` pointers to the source code line and column numbers
   for the instruction at `byte_offset`. Sets the value to `0` when
   information is not available for any particular element.

   Returns `1` if the function succeeds and 0 otherwise.

   New in version 3.11

**`PyObject* PyCode_GetCode(PyCodeObject *co)`**

   Equivalent to the Python code `getattr(co, 'co_code')`.
   Returns a strong reference to a `PyBytesObject` representing the
   bytecode in a code object. On error, `NULL` is returned and an exception
   is raised.

   This `PyBytesObject` may be created on-demand by the interpreter and does
   not necessarily represent the bytecode actually executed by CPython. The
   primary use case for this function is debuggers and profilers.

   New in version 3.11

**`PyObject* PyCode_GetVarnames(PyCodeObject *co)`**

   Equivalent to the Python code `getattr(co, 'co_varnames')`.
   Returns a new reference to a `PyTupleObject` containing the names of
   the local variables. On error, `NULL` is returned and an exception
   is raised.

   New in version 3.11

**`PyObject* PyCode_GetCellvars(PyCodeObject *co)`**

   Equivalent to the Python code `getattr(co, 'co_cellvars')`.
   Returns a new reference to a `PyTupleObject` containing the names of
   the local variables that are referenced by nested functions. On error, `NULL`
   is returned and an exception is raised.

   New in version 3.11

**`PyObject* PyCode_GetFreevars(PyCodeObject *co)`**

   Equivalent to the Python code `getattr(co, 'co_freevars')`.
   Returns a new reference to a `PyTupleObject` containing the names of
   the `free (closure) variables`. On error, `NULL` is returned
   and an exception is raised.

   New in version 3.11

**`int PyCode_AddWatcher(PyCode_WatchCallback callback)`**

   Register *callback* as a code object watcher for the current interpreter.
   Return an ID which may be passed to `PyCode_ClearWatcher`.
   In case of error (e.g. no more watcher IDs available),
   return `-1` and set an exception.

   New in version 3.12

**`int PyCode_ClearWatcher(int watcher_id)`**

   Clear watcher identified by *watcher_id* previously returned from
   `PyCode_AddWatcher` for the current interpreter.
   Return `0` on success, or `-1` and set an exception on error
   (e.g. if the given *watcher_id* was never registered.)

   New in version 3.12

**`PyCodeEvent`**

   Enumeration of possible code object watcher events:
   - `PY_CODE_EVENT_CREATE`
   - `PY_CODE_EVENT_DESTROY`

   New in version 3.12

**`PY_FOREACH_CODE_EVENT(V)`**

   Apply the macro *V* to each suffix of `PyCodeEvent`
   constants.
   Currently expands to `V(CREATE) V(DESTROY)`.
   The macro *V* must accept one event name and supply any punctuation
   needed between expansions.

**`int (*PyCode_WatchCallback)(PyCodeEvent event, PyCodeObject* co)`**

   Type of a code object watcher callback function.

   If *event* is `PY_CODE_EVENT_CREATE`, then the callback is invoked
   after *co* has been fully initialized. Otherwise, the callback is invoked
   before the destruction of *co* takes place, so the prior state of *co*
   can be inspected.

   If *event* is `PY_CODE_EVENT_DESTROY`, taking a reference in the callback
   to the about-to-be-destroyed code object will resurrect it and prevent it
   from being freed at this time. When the resurrected object is destroyed
   later, any watcher callbacks active at that time will be called again.

   Users of this API should not rely on internal runtime implementation
   details. Such details may include, but are not limited to, the exact
   order and timing of creation and destruction of code objects. While
   changes in these details may result in differences observable by watchers
   (including whether a callback is invoked or not), it does not change
   the semantics of the Python code being executed.

   If the callback sets an exception, it must return `-1`; this exception will
   be printed as an unraisable exception using `PyErr_WriteUnraisable`.
   Otherwise it should return `0`.

   There may already be a pending exception set on entry to the callback. In
   this case, the callback should return `0` with the same exception still
   set. This means the callback may not call any other API that can set an
   exception unless it saves and clears the exception state first, and restores
   it before returning.

   New in version 3.12

**`PyObject *PyCode_Optimize(PyObject *code, PyObject *consts, PyObject *names, PyObject *lnotab_obj)`**

   This is a function that does nothing.

   Prior to Python 3.10, this function would perform basic optimizations to a
   code object.

   Changed in version 3.10
      This function now does nothing.

---
Source: Python documentation, https://docs.python.org/3/c-api/code.html. Licence: PSF License 2, examples 0BSD.
