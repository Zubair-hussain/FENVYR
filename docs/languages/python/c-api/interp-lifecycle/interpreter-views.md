# Interpreter initialization and finalization: Interpreter views

In some cases, it may be necessary to access an interpreter that may have been
deleted. This can be done using interpreter views.

**`PyInterpreterView`**

   An opaque view of an interpreter.

   This is a thread-safe way to access an interpreter that may be
   finalizing or already destroyed.

   New in version 3.15

**`PyInterpreterView *PyInterpreterView_FromCurrent(void)`**

   Create a view to the current interpreter.

   This function is generally meant to be used alongside
   `PyInterpreterGuard_FromView` or `PyThreadState_EnsureFromView`.

   On success, this function returns a view to the current interpreter; on
   failure, it returns `NULL` with an exception set.

   The caller must hold an `attached thread state`.

   New in version 3.15

**`void PyInterpreterView_Close(PyInterpreterView *view)`**

   Close an interpreter view.

   If an interpreter view is never closed, the view's memory will never be
   freed, but there are no other consequences. (In contrast, forgetting to
   close a guard will infinitely hang the main thread during finalization.)

   This function cannot fail, and the caller doesn't need to hold an
   `attached thread state`.

   New in version 3.15

**`PyInterpreterView *PyInterpreterView_FromMain(void)`**

   Create a view for the main interpreter (the first and default
   interpreter in a Python process; see
   `PyInterpreterState_Main`).

   On success, this function returns a view to the main
   interpreter; on failure, it returns `NULL` without an exception set.
   Failure indicates that the process is out of memory.

   Use this function when an interpreter pointer or view cannot be supplied
   by the caller, such as when a native threading library does not provide a
   `void *arg` parameter that could carry a `PyInterpreterGuard` or
   `PyInterpreterView`. In code that supports subinterpreters, prefer
   `PyInterpreterView_FromCurrent` so the guard tracks the calling
   interpreter rather than the main one.

   The caller does not need to hold an `attached thread state`.

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/c-api/interp-lifecycle.html. Licence: PSF License 2, examples 0BSD.
