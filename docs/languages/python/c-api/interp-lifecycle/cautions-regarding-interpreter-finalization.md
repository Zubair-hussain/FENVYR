# Interpreter initialization and finalization: Cautions regarding interpreter finalization

In the late stage of `interpreter shutdown`, after attempting to wait for
non-daemon threads to exit (though this can be interrupted by
`KeyboardInterrupt`) and running the `atexit` functions, the runtime
is marked as finalizing, meaning that `Py_IsFinalizing` and
`sys.is_finalizing` return true.  At this point, only the finalization
thread (the thread that initiated finalization; this is typically the main thread)
is allowed to `attach` a thread state.

Other threads that attempt to attach during finalization, either explicitly
(such as via `PyThreadState_Ensure` or `Py_END_ALLOW_THREADS`)
or implicitly (such as in-between bytecode instructions), will enter a
**permanently blocked state**. Generally, this is harmless, but this can
result in deadlocks. For example, a thread may be permanently blocked while
holding a lock, meaning that the finalization thread can never acquire that
lock.

Prior to CPython 3.13, the thread would exit instead of hanging,
which led to other issues (see the warning note at
`PyThread_exit_thread`).

Gross? Yes. Starting in Python 3.15, there are a number of C APIs that make
it possible to avoid these issues by temporarily preventing finalization:

**See also:**

   `788` explains the design, motivation and rationale
   for these APIs.

**`PyInterpreterGuard`**

   An opaque interpreter guard structure.

   By holding an interpreter guard, the caller can ensure that the interpreter
   will not finalize until the guard is closed (through
   `PyInterpreterGuard_Close`).

   When a guard is held, a thread attempting to finalize the interpreter will
   block until the guard is closed before starting finalization.
   After finalization has started, threads are forever unable to acquire
   guards for that interpreter. This means that if you forget to close an
   interpreter guard, the process will **permanently hang** during
   finalization!

   Holding a guard for an interpreter is similar to holding a
   `strong reference` to a Python object, except finalization does not happen
   automatically after all guards are released: it requires an explicit
   `Py_EndInterpreter` call.

   New in version 3.15

**`PyInterpreterGuard *PyInterpreterGuard_FromCurrent(void)`**

   Create a finalization guard for the current interpreter. This will prevent
   finalization until the guard is closed.

   For example:

```c
// Temporarily prevent finalization.
PyInterpreterGuard *guard = PyInterpreterGuard_FromCurrent();
if (guard == NULL) {
   // Finalization has already started or we're out of memory.
   return NULL;
}

Py_BEGIN_ALLOW_THREADS;
// Do some critical processing here. For example, we can safely acquire
// locks that might be acquired by the finalization thread.
Py_END_ALLOW_THREADS;

// Now that we're done with our critical processing, the interpreter is
// allowed to finalize again.
PyInterpreterGuard_Close(guard);
```

   On success, this function returns a guard for the current interpreter;
   on failure, it returns `NULL` with an exception set.

   This function will fail only if the current interpreter has already started
   finalizing, or if the process is out of memory.

   The guard pointer returned by this function must be eventually closed
   with `PyInterpreterGuard_Close`; failing to do so will result in
   the Python process infinitely hanging.

   The caller must hold an `attached thread state`.

   New in version 3.15

**`PyInterpreterGuard *PyInterpreterGuard_FromView(PyInterpreterView *view)`**

   Create a finalization guard for an interpreter through a view.

   On success, this function returns a guard to the interpreter
   represented by *view*. The view is still valid after calling this
   function. The guard must eventually be closed with
   `PyInterpreterGuard_Close`.

   If the interpreter no longer exists, is already finalizing, or out of memory,
   then this function returns `NULL` without setting an exception.

   The caller does not need to hold an `attached thread state`.

   New in version 3.15

**`void PyInterpreterGuard_Close(PyInterpreterGuard *guard)`**

   Close an interpreter guard, allowing the interpreter to start
   finalization if no other guards remain. If an interpreter guard
   is never closed, the interpreter will infinitely wait when trying
   to enter finalization!

   After an interpreter guard is closed, it may not be used in
   `PyThreadState_Ensure`. Doing so will result in undefined
   behavior.

   This function cannot fail, and the caller doesn't need to hold an
   `attached thread state`.

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/c-api/interp-lifecycle.html. Licence: PSF License 2, examples 0BSD.
