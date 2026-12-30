# Thread states and the global interpreter lock: Asynchronous notifications

A mechanism is provided to make asynchronous notifications to the main
interpreter thread.  These notifications take the form of a function
pointer and a void pointer argument.

**`int Py_AddPendingCall(int (*func)(void *), void *arg)`**

   Schedule a function to be called from the main interpreter thread.  On
   success, `0` is returned and *func* is queued for being called in the
   main thread.  On failure, `-1` is returned without setting any exception.

   When successfully queued, *func* will be *eventually* called from the
   main interpreter thread with the argument *arg*.  It will be called
   asynchronously with respect to normally running Python code, but with
   both these conditions met:

   * on a `bytecode` boundary;
   * with the main thread holding an `attached thread state`
     (*func* can therefore use the full C API).

   *func* must return `0` on success, or `-1` on failure with an exception
   set.  *func* won't be interrupted to perform another asynchronous
   notification recursively, but it can still be interrupted to switch
   threads if the `thread state` is detached.

   This function doesn't need an `attached thread state`. However, to call this
   function in a subinterpreter, the caller must have an `attached thread state`.
   Otherwise, the function *func* can be scheduled to be called from the wrong interpreter.

   **Warning:**
      This is a low-level function, only useful for very special cases.
      There is no guarantee that *func* will be called as quick as
      possible.  If the main thread is busy executing a system call,
      *func* won't be called before the system call returns.  This
      function is generally **not** suitable for calling Python code from
      arbitrary C threads.  Instead, use `PyThreadState_EnsureFromView`.

   New in version 3.1

   Changed in version 3.9
      If this function is called in a subinterpreter, the function *func* is
      now scheduled to be called from the subinterpreter, rather than being
      called from the main interpreter. Each subinterpreter now has its own
      list of scheduled calls.

   Changed in version 3.12
      This function now always schedules *func* to be run in the main
      interpreter.

**`int Py_MakePendingCalls(void)`**

   Execute all pending calls. This is usually executed automatically by the
   interpreter.

   This function returns `0` on success, and returns `-1` with an exception
   set on failure.

   If this is not called in the main thread of the main
   interpreter, this function does nothing and returns `0`.
   The caller must hold an `attached thread state`.

   New in version 3.1

   Changed in version 3.12
      This function only runs pending calls in the main interpreter.

**`int PyThreadState_SetAsyncExc(unsigned long id, PyObject *exc)`**

   Schedule an exception to be raised asynchronously in a thread.
   If the thread has a previously scheduled exception, it is overwritten.

   The *id* argument is the thread id of the target thread, as returned by
   `PyThread_get_thread_ident`.
   *exc* is the class of the exception to be raised, or `NULL` to clear
   the pending exception (if any).

   Return the number of affected thread states.
   This is normally `1` if *id* is found, even when no change was
   made (the given *exc* was already pending, or *exc* is `NULL` but
   no exception is pending).
   If the thread id isn't found, return `0`.  This raises no exceptions.

   To prevent naive misuse, you must write your own C extension to call this.
   This function must be called with an `attached thread state`.
   This function does not `steal` any references to *exc*.
   This function does not necessarily interrupt system calls such as
   `time.sleep`.

   Changed in version 3.7
      The type of the *id* parameter changed from `long` to
      `unsigned long`.

---
Source: Python documentation, https://docs.python.org/3/c-api/threads.html. Licence: PSF License 2, examples 0BSD.
