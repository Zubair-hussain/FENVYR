# Thread states and the global interpreter lock

Unless on a `free-threaded build` of `CPython`,
the Python interpreter is generally not thread-safe.  In order to support
multi-threaded Python programs, there's a global lock, called the `global
interpreter lock` or `GIL`, that must be held by a thread before
accessing Python objects. Without the lock, even the simplest operations
could cause problems in a multi-threaded program: for example, when
two threads simultaneously increment the reference count of the same object, the
reference count could end up being incremented only once instead of twice.

As such, only a thread that holds the GIL may operate on Python objects or
invoke Python's C API.

In order to emulate concurrency, the interpreter regularly tries to switch
threads between bytecode instructions (see `sys.setswitchinterval`).
This is why locks are also necessary for thread-safety in pure-Python code.

Additionally, the global interpreter lock is released around blocking I/O
operations, such as reading or writing to a file. From the C API, this is done
by `detaching the thread state`.

The Python interpreter keeps some thread-local information inside
a data structure called `PyThreadState`, known as a `thread state`.
Each thread has a thread-local pointer to a `PyThreadState`; a thread state
referenced by this pointer is considered to be `attached`.

A thread can only have one `attached thread state` at a time. An attached
thread state is typically analogous with holding the GIL, except on
free-threaded builds.  On builds with the GIL enabled, attaching a thread state
will block until the GIL can be acquired. However, even on builds with the GIL
disabled, it is still required to have an attached thread state, as the interpreter
needs to keep track of which threads may access Python objects.

**Note:**

   Even on the free-threaded build, attaching a thread state may block, as the
   GIL can be re-enabled or threads might be temporarily suspended (such as during
   a garbage collection).

Generally, there will always be an attached thread state when using Python's
C API, including during embedding and when implementing methods, so it's uncommon
to need to set up a thread state on your own. Only in some specific cases, such
as in a `Py_BEGIN_ALLOW_THREADS` block or in a fresh thread, will the
thread not have an attached thread state.
If uncertain, check if `PyThreadState_GetUnchecked` returns `NULL`.

If it turns out that you do need to create a thread state, it is recommended to
use `PyThreadState_Ensure` or `PyThreadState_EnsureFromView`,
which will manage the thread state for you.

---
Source: Python documentation, https://docs.python.org/3/c-api/threads.html. Licence: PSF License 2, examples 0BSD.
