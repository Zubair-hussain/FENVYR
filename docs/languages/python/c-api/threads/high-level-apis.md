# Thread states and the global interpreter lock: High-level APIs

These are the most commonly used types and functions when writing multi-threaded
C extensions.

**`PyThreadState`**

   This data structure represents the state of a single thread.  The only public
   data member is:

   **`PyInterpreterState *interp`**

      This thread's interpreter state.

**`PyThreadState* PyEval_SaveThread()`**

   Detach the `attached thread state` and return it.
   The thread will have no `thread state` upon returning.

**`void PyEval_RestoreThread(PyThreadState *tstate)`**

   Set the `attached thread state` to *tstate*.
   The passed `thread state` **should not** be `attached`,
   otherwise deadlock ensues. *tstate* will be attached upon returning.

   **Note:**
      Calling this function from a thread when the runtime is finalizing will
      hang the thread until the program exits, even if the thread was not
      created by Python.  Refer to
      `cautions-regarding-runtime-finalization` for more details.

   Changed in version 3.14
      Hangs the current thread, rather than terminating it, if called while the
      interpreter is finalizing.

**`PyThreadState* PyThreadState_Get()`**

   Return the `attached thread state`. If the thread has no attached
   thread state, (such as when inside of `Py_BEGIN_ALLOW_THREADS`
   block), then this issues a fatal error (so that the caller needn't check
   for `NULL`).

   See also `PyThreadState_GetUnchecked`.

**`PyThreadState* PyThreadState_GetUnchecked()`**

   Similar to `PyThreadState_Get`, but don't kill the process with a
   fatal error if it is NULL. The caller is responsible to check if the result
   is NULL.

   New in version 3.13
      In Python 3.5 to 3.12, the function was private and known as
      `_PyThreadState_UncheckedGet()`.

**`PyThreadState* PyThreadState_Swap(PyThreadState *tstate)`**

   Set the `attached thread state` to *tstate*, and return the
   `thread state` that was attached prior to calling.

   This function is safe to call without an `attached thread state`; it
   will simply return `NULL` indicating that there was no prior thread state.

   **See also:**
      `PyEval_ReleaseThread`

   **Note:**
      Similar to `PyGILState_Ensure`, this function will hang the
      thread if the runtime is finalizing.

---
Source: Python documentation, https://docs.python.org/3/c-api/threads.html. Licence: PSF License 2, examples 0BSD.
