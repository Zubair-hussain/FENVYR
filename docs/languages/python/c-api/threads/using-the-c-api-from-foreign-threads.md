# Thread states and the global interpreter lock: Using the C API from foreign threads

When threads are created using the dedicated Python APIs (such as the
`threading` module), a thread state is automatically associated with them,
However, when a thread is created from native code (for example, by a
third-party library with its own thread management), it doesn't hold an
attached thread state.

If you need to call Python code from these threads (often this will be part
of a callback API provided by the aforementioned third-party library),
you must first register these threads with the interpreter by
creating a new thread state and attaching it.

The easiest way to do this is through `PyThreadState_Ensure`
or `PyThreadState_EnsureFromView`.

**Note:**
   These functions require an argument pointing to the desired
   interpreter; such a pointer can be acquired via a call to
   `PyInterpreterGuard_FromCurrent` (for `PyThreadState_Ensure`) or
   `PyInterpreterView_FromCurrent` (for `PyThreadState_EnsureFromView`)
   from the function that creates the thread. If no pointer is available (such
   as when the given native thread library doesn't provide a data argument),
   `PyInterpreterView_FromMain` can be used to get a view for the main
   interpreter, but note that this will make the code incompatible with
   subinterpreters.

For example:

```python
// The return value of PyInterpreterGuard_FromCurrent() from the
// function that created this thread.
PyInterpreterGuard *guard = thread_data->guard;

// Create a new thread state for the interpreter.
PyThreadStateToken *token = PyThreadState_Ensure(guard);
if (token == NULL) {
   PyInterpreterGuard_Close(guard);
   return;
}

// We have a valid thread state -- perform Python actions here.
result = CallSomeFunction();
// Evaluate result or handle exceptions.

// Release the thread state. No calls to the C API are allowed beyond this
// point.
PyThreadState_Release(token);
PyInterpreterGuard_Close(guard);
```

Keep in mind that calling `PyThreadState_Ensure` might not always create a new
thread state, and calling `PyThreadState_Release` might not always detach it.
These functions may reuse an existing attached thread state, or may re-attach
a thread state that was previously attached for the current thread.

**See also:**
   `788`

### Reusing a thread state across repeated calls

Creating and destroying a `PyThreadState` is not free, and is more
expensive on a `free-threaded build`.  A foreign thread that calls into
the interpreter many times -- for example, a worker thread in a native thread
pool -- should avoid creating a fresh thread state on every entry and
destroying it on every exit.  Instead, set up one thread state when the thread
starts (or lazily on its first call into Python), attach and detach it around
each call, and tear it down once when the thread exits.

Manage the thread state explicitly with `PyThreadState_New`, attaching
and detaching it with `PyEval_RestoreThread` and
`PyEval_SaveThread`.  This happens in three distinct phases, at
different points in the thread's life.

When the thread starts, create one thread state for it.  `interp` is the
target interpreter, captured by the code that created this thread while it held
an attached thread state (for example via `PyInterpreterState_Get`):

```python
PyThreadState *tstate = PyThreadState_New(interp);
```

Then, on each call into Python -- which may happen many times over the thread's
life -- attach the thread state, make the Python C API calls that require it,
and detach again so the thread does not hold the GIL while off doing non-Python
work:

```python
PyEval_RestoreThread(tstate);
result = CallSomeFunction();  /* your Python C API calls go here */
PyEval_SaveThread();
```

When the thread is finished calling into Python, destroy the thread state once:

```python
PyEval_RestoreThread(tstate);
PyThreadState_Clear(tstate);
PyThreadState_DeleteCurrent();
```

The general-purpose entry points for calling in from a foreign thread --
`PyThreadState_Ensure` and the older `PyGILState_Ensure` -- do
*not* guarantee a persistent thread state: their thread-state lifetime is
deliberately implementation-defined, so a matched acquire/release pair may
create and destroy a thread state each time.  Use `PyThreadState_New`,
as shown here, whenever you specifically want to reuse one thread state across
calls.

The code that created the foreign thread must arrange for the shutdown sequence
to run before the thread exits, and before `Py_FinalizeEx` is called.
If interpreter finalization begins first, the shutdown
`PyEval_RestoreThread` call will hang the thread rather than return (see
`cautions-regarding-runtime-finalization`).  If the thread exits without
running the shutdown sequence, the thread state is leaked for the remainder of
the process.

### Attaching/detaching thread states

**`PyThreadStateToken *PyThreadState_Ensure(PyInterpreterGuard *guard)`**

   Ensure that the thread has an attached thread state for the
   interpreter protected by *guard*, and thus can safely invoke that
   interpreter.

   It is OK to call this function if the thread already has an
   attached thread state, as long as there is a subsequent call to
   `PyThreadState_Release` that matches this one (meaning that "nested"
   calls to this function are permitted).

   The function's effect (if any) will be reversed by the matching call to
   `PyThreadState_Release`.

   On error, this function returns `NULL` *without* an exception set.
   Do not call `PyThreadState_Release` in this case.

   On success, this function returns a pointer value that must be passed
   to the matching call to `PyThreadState_Release`.

   The conditions in which this function creates a new `thread state` are
   considered unstable and implementation-dependent. If you need to control the
   exact lifetime of a thread state, consider using `PyThreadState_New`.
   However, do not avoid this function solely on the basis that the lifetime
   of the thread state may be inconsistent across versions; changes to this
   function will be done with caution and in a backwards-compatible manner.
   In particular, the saving of thread-local variables and similar state will
   be retained across Python versions.

   **CPython detail:**

      The exact behavior of whether this function creates a new thread state is
      described below, but be aware that this may change in the future.

      First, this function checks if an attached thread state is present.
      If there is, this function then checks if the interpreter of that
      thread state matches the interpreter guarded by *guard*. If that is
      the case, this function simply marks the thread state as being used
      by a `PyThreadState_Ensure` call and returns.

      If there is no attached thread state, then this function checks if any
      thread state has been used by the current OS thread. (This is
      returned by `PyGILState_GetThisThreadState`.)
      If there was, then this function checks if that thread state's interpreter
      matches *guard*. If it does, it is re-attached and marked as used.

      Otherwise, if both of the above cases fail, a new thread state is created
      for *guard*. It is then attached and marked as owned by `PyThreadState_Ensure`.

   New in version 3.15

**`PyThreadStateToken *PyThreadState_EnsureFromView(PyInterpreterView *view)`**

   Get an attached thread state for the interpreter referenced by *view*.

   The behavior and return value are the same as for `PyThreadState_Ensure`;
   additionally, if the function succeeds, the interpreter referenced by *view* will
   be implicitly guarded. The guard will be released upon the corresponding
   `PyThreadState_Release` call.

   New in version 3.15

**`void PyThreadState_Release(PyThreadStateToken *token)`**

   Undo a `PyThreadState_Ensure` or
   `PyThreadState_EnsureFromView` call.

   This must be called exactly once for each successful *Ensure* call, with
   *token* set to that call's return value.

   The state that was attached before the corresponding *Ensure* call
   (if any) will be attached when `PyThreadState_Release` returns.

   The exact behavior of whether this function deletes a thread state is
   considered unstable and implementation-dependent.

   **CPython detail:**

      Currently, this function will decrement an internal counter on the
      attached thread state. If this counter ever reaches below zero, this
      function emits a fatal error (via `Py_FatalError`).

      If the attached thread state is owned by `PyThreadState_Ensure`, then the
      attached thread state will be deallocated and deleted upon the internal counter
      reaching zero. Otherwise, nothing happens when the counter reaches zero.

   New in version 3.15

**`PyThreadStateToken`**

   An opaque token retrieved from a `PyThreadState_Ensure` call
   and passed to a corresponding `PyThreadState_Release` call.

---
Source: Python documentation, https://docs.python.org/3/c-api/threads.html. Licence: PSF License 2, examples 0BSD.
