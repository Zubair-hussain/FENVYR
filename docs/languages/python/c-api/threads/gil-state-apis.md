# Thread states and the global interpreter lock: GIL-state APIs

The following APIs are generally not compatible with subinterpreters and
will hang the process during interpreter finalization (see
`cautions-regarding-runtime-finalization`). As such, these APIs were
`soft deprecated` in Python 3.15 in favor of the `new APIs`.

**`PyGILState_STATE`**

   The type of the value returned by `PyGILState_Ensure` and passed to
   `PyGILState_Release`.

   **`PyGILState_LOCKED`**

      The GIL was already held when `PyGILState_Ensure` was called.

   **`PyGILState_UNLOCKED`**

      The GIL was not held when `PyGILState_Ensure` was called.

**`PyGILState_STATE PyGILState_Ensure()`**

   Ensure that the current thread is ready to call the Python C API regardless
   of the current state of Python, or of the `attached thread state`. This may
   be called as many times as desired by a thread as long as each call is
   matched with a call to `PyGILState_Release`. In general, other
   thread-related APIs may be used between `PyGILState_Ensure` and
   `PyGILState_Release` calls as long as the thread state is restored to
   its previous state before the Release().  For example, normal usage of the
   `Py_BEGIN_ALLOW_THREADS` and `Py_END_ALLOW_THREADS` macros is
   acceptable.

   The return value is an opaque "handle" to the `attached thread state` when
   `PyGILState_Ensure` was called, and must be passed to
   `PyGILState_Release` to ensure Python is left in the same state. Even
   though recursive calls are allowed, these handles *cannot* be shared - each
   unique call to `PyGILState_Ensure` must save the handle for its call
   to `PyGILState_Release`.

   When the function returns, there will be an `attached thread state`
   and the thread will be able to call arbitrary Python code.

   This function has no way to return an error. As such, errors are either fatal
   (that is, they send `SIGABRT` and crash the process; see
   `Py_FatalError`), or the thread will be permanently blocked (such as
   during interpreter finalization).

   **Warning:**
      Calling this function when the interpreter is finalizing will
      infinitely hang the thread, which may cause deadlocks.
      `cautions-regarding-runtime-finalization` for more details.

      In addition, this function generally does not work with subinterpreters
      when used from foreign threads, because this function has no way of
      knowing which interpreter created the thread (and as such, will implicitly
      pick the main interpreter).

   Changed in version 3.14
      Hangs the current thread, rather than terminating it, if called while the
      interpreter is finalizing.

      Use `PyThreadState_Ensure` or
      `PyThreadState_EnsureFromView` instead.

**`void PyGILState_Release(PyGILState_STATE)`**

   Release any resources previously acquired.  After this call, Python's state will
   be the same as it was prior to the corresponding `PyGILState_Ensure` call
   (but generally this state will be unknown to the caller, hence the use of the
   GIL-state API).

   Every call to `PyGILState_Ensure` must be matched by a call to
   `PyGILState_Release` on the same thread.

      Use `PyThreadState_Release` instead.

**`PyThreadState* PyGILState_GetThisThreadState()`**

   Get the `thread state` that was most recently `attached` for this thread. (If the most recent thread state
   has been deleted, this returns `NULL`.)

   If the caller has an attached thread state, it is returned.

   In other terms, this function returns the thread state that will be used by
   `PyGILState_Ensure`. If this returns `NULL`, then
   `PyGILState_Ensure` will create a new thread state.

   This function cannot fail.

      Use `PyThreadState_Get` or `PyThreadState_GetUnchecked`
      instead.

**`int PyGILState_Check()`**

   Return `1` if the current thread has an `attached thread state`
   that matches the thread state returned by
   `PyGILState_GetThisThreadState`. If the caller has no attached thread
   state or it otherwise doesn't match, then this returns `0`.

   If the current Python process has ever created a subinterpreter, this
   function will *always* return `1`.

   This is mainly a helper/diagnostic function.

   New in version 3.4

      Use `PyThreadState_GetUnchecked() != NULL` instead.

---
Source: Python documentation, https://docs.python.org/3/c-api/threads.html. Licence: PSF License 2, examples 0BSD.
