# Thread states and the global interpreter lock: Low-level APIs

**`PyThreadState* PyThreadState_New(PyInterpreterState *interp)`**

   Create a new thread state object belonging to the given interpreter object.
   An `attached thread state` is not needed.

**`void PyThreadState_Clear(PyThreadState *tstate)`**

   Reset all information in a `thread state` object.  *tstate*
   must be `attached`

   Changed in version 3.9
      This function now calls the `PyThreadState.on_delete` callback.
      Previously, that happened in `PyThreadState_Delete`.

   Changed in version 3.13
      The `PyThreadState.on_delete` callback was removed.

**`void PyThreadState_Delete(PyThreadState *tstate)`**

   Destroy a `thread state` object.  *tstate* should not
   be `attached` to any thread.
   *tstate* must have been reset with a previous call to
   `PyThreadState_Clear`.

**`void PyThreadState_DeleteCurrent(void)`**

   Detach the `attached thread state` (which must have been reset
   with a previous call to `PyThreadState_Clear`) and then destroy it.

   No `thread state` will be `attached` upon
   returning.

**`PyFrameObject* PyThreadState_GetFrame(PyThreadState *tstate)`**

   Get the current frame of the Python thread state *tstate*.

   Return a `strong reference`. Return `NULL` if no frame is currently
   executing.

   See also `PyEval_GetFrame`.

   *tstate* must not be `NULL`, and must be `attached`.

   New in version 3.9

**`uint64_t PyThreadState_GetID(PyThreadState *tstate)`**

   Get the unique `thread state` identifier of the Python thread state *tstate*.

   *tstate* must not be `NULL`, and must be `attached`.

   New in version 3.9

**`PyInterpreterState* PyThreadState_GetInterpreter(PyThreadState *tstate)`**

   Get the interpreter of the Python thread state *tstate*.

   *tstate* must not be `NULL`, and must be `attached`.

   New in version 3.9

**`void PyThreadState_EnterTracing(PyThreadState *tstate)`**

   Suspend tracing and profiling in the Python thread state *tstate*.

   Resume them using the `PyThreadState_LeaveTracing` function.

   New in version 3.11

**`void PyThreadState_LeaveTracing(PyThreadState *tstate)`**

   Resume tracing and profiling in the Python thread state *tstate* suspended
   by the `PyThreadState_EnterTracing` function.

   See also `PyEval_SetTrace` and `PyEval_SetProfile`
   functions.

   New in version 3.11

**`int PyUnstable_ThreadState_SetStackProtection(PyThreadState *tstate, void *stack_start_addr, size_t stack_size)`**

   Set the stack protection start address and stack protection size
   of a Python thread state.

   On success, return `0`.
   On failure, set an exception and return `-1`.

   CPython implements `recursion control` for C code by raising
   `RecursionError` when it notices that the machine execution stack is close
   to overflow. See for example the `Py_EnterRecursiveCall` function.
   For this, it needs to know the location of the current thread's stack, which it
   normally gets from the operating system.
   When the stack is changed, for example using context switching techniques like the
   Boost library's `boost::context`, you must call
   `PyUnstable_ThreadState_SetStackProtection` to inform CPython of the change.

   Call `PyUnstable_ThreadState_SetStackProtection` either before
   or after changing the stack.
   Do not call any other Python C API between the call and the stack
   change.

   See `PyUnstable_ThreadState_ResetStackProtection` for undoing this operation.

   New in version 3.15

**`void PyUnstable_ThreadState_ResetStackProtection(PyThreadState *tstate)`**

   Reset the stack protection start address and stack protection size
   of a Python thread state to the operating system defaults.

   See `PyUnstable_ThreadState_SetStackProtection` for an explanation.

   New in version 3.15

**`PyObject* PyThreadState_GetDict()`**

   Return a dictionary in which extensions can store thread-specific state
   information.  Each extension should use a unique key to store a state in
   the dictionary.  It is okay to call this function when no `thread state`
   is `attached`. If this function returns
   `NULL` and no exception has been raised, then the caller should assume no
   thread state is attached.

**`void PyEval_AcquireThread(PyThreadState *tstate)`**

   `Attach` *tstate* to the current thread,
   which must not be `NULL` or already `attached`.

   The calling thread must not already have an `attached thread state`.

   **Note:**
      Calling this function from a thread when the runtime is finalizing will
      hang the thread until the program exits, even if the thread was not
      created by Python.  Refer to
      `cautions-regarding-runtime-finalization` for more details.

   Changed in version 3.8
      Updated to be consistent with `PyEval_RestoreThread`,
      `Py_END_ALLOW_THREADS`, and `PyGILState_Ensure`,
      and terminate the current thread if called while the interpreter is finalizing.

   Changed in version 3.14
      Hangs the current thread, rather than terminating it, if called while the
      interpreter is finalizing.

   `PyEval_RestoreThread` is a higher-level function which is always
   available (even when threads have not been initialized).

**`void PyEval_ReleaseThread(PyThreadState *tstate)`**

   Detach the `attached thread state`.
   The *tstate* argument, which must not be `NULL`, is only used to check
   that it represents the `attached thread state` --- if it isn't, a fatal error is
   reported.

   `PyEval_SaveThread` is a higher-level function which is always
   available (even when threads have not been initialized).

---
Source: Python documentation, https://docs.python.org/3/c-api/threads.html. Licence: PSF License 2, examples 0BSD.
