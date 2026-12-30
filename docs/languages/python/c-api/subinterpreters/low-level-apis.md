# Multiple interpreters in a Python process: Low-level APIs

All of the following functions must be called after `Py_Initialize`.

Changed in version 3.7
   `Py_Initialize()` now initializes the `GIL`
   and sets an `attached thread state`.

**`PyInterpreterState* PyInterpreterState_New()`**

   Create a new interpreter state object.  An `attached thread state` is not needed,
   but may optionally exist if it is necessary to serialize calls to this
   function.

**`void PyInterpreterState_Clear(PyInterpreterState *interp)`**

   Reset all information in an interpreter state object.  There must be
   an `attached thread state` for the interpreter.

**`void PyInterpreterState_Delete(PyInterpreterState *interp)`**

   Destroy an interpreter state object.  There **should not** be an
   `attached thread state` for the target interpreter. The interpreter
   state must have been reset with a previous call to `PyInterpreterState_Clear`.

---
Source: Python documentation, https://docs.python.org/3/c-api/subinterpreters.html. Licence: PSF License 2, examples 0BSD.
