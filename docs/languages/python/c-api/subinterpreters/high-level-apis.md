# Multiple interpreters in a Python process: High-level APIs

**`PyInterpreterState`**

   This data structure represents the state shared by a number of cooperating
   threads.  Threads belonging to the same interpreter share their module
   administration and a few other internal items. There are no public members in
   this structure.

   Threads belonging to different interpreters initially share nothing, except
   process state like available memory, open file descriptors and such.  The global
   interpreter lock is also shared by all threads, regardless of to which
   interpreter they belong.

   Changed in version 3.12

      `684` introduced the possibility
      of a `per-interpreter GIL`.
      See `Py_NewInterpreterFromConfig`.

**`PyInterpreterState* PyInterpreterState_Get(void)`**

   Get the current interpreter.

   Issue a fatal error if there is no `attached thread state`.
   It cannot return NULL.

   New in version 3.9

**`int64_t PyInterpreterState_GetID(PyInterpreterState *interp)`**

   Return the interpreter's unique ID.  If there was any error in doing
   so then `-1` is returned and an error is set.

   The caller must have an `attached thread state`.

   New in version 3.7

**`PyObject* PyInterpreterState_GetDict(PyInterpreterState *interp)`**

   Return a dictionary in which interpreter-specific data may be stored.
   If this function returns `NULL` then no exception has been raised and
   the caller should assume no interpreter-specific dict is available.

   This is not a replacement for `PyModule_GetState()`, which
   extensions should use to store interpreter-specific state information.

   The returned dictionary is borrowed from the interpreter and is valid until
   interpreter shutdown.

   New in version 3.8

**`PyObject* (*_PyFrameEvalFunction)(PyThreadState *tstate, _PyInterpreterFrame *frame, int throwflag)`**

   Type of a frame evaluation function.

   The *throwflag* parameter is used by the `throw()` method of generators:
   if non-zero, handle the current exception.

   Changed in version 3.9
      The function now takes a *tstate* parameter.

   Changed in version 3.11
      The *frame* parameter changed from `PyFrameObject*` to `_PyInterpreterFrame*`.

**`_PyFrameEvalFunction _PyInterpreterState_GetEvalFrameFunc(PyInterpreterState *interp)`**

   Get the frame evaluation function.

   See the `523` "Adding a frame evaluation API to CPython".

   New in version 3.9

**`void _PyInterpreterState_SetEvalFrameFunc(PyInterpreterState *interp, _PyFrameEvalFunction eval_frame)`**

   Set the frame evaluation function.

   See the `523` "Adding a frame evaluation API to CPython".

   New in version 3.9

**`void _PyInterpreterState_SetEvalFrameAllowSpecialization(PyInterpreterState *interp, int allow_specialization)`**

   Enables or disables specialization why a custom frame evaluator is in place.

   If *allow_specialization* is non-zero, the adaptive specializer will
   continue to specialize bytecodes even though a custom eval frame function
   is set. When *allow_specialization* is zero, setting a custom eval frame
   disables specialization. The standard interpreter loop will continue to deopt
   while a frame evaluation API is in place - the frame evaluation function needs
   to handle the specialized opcodes to take advantage of this.

   New in version 3.15

**`int _PyInterpreterState_IsSpecializationEnabled(PyInterpreterState *interp)`**

   Return non-zero if adaptive specialization is enabled for the interpreter.
   Specialization is enabled when no custom eval frame function is set, or
   when one is set with *allow_specialization* enabled.

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/c-api/subinterpreters.html. Licence: PSF License 2, examples 0BSD.
