# Thread states and the global interpreter lock: Cautions about fork()

Another important thing to note about threads is their behaviour in the face
of the C `fork` call. On most systems with `fork`, after a
process forks only the thread that issued the fork will exist.  This has a
concrete impact both on how locks must be handled and on all stored state
in CPython's runtime.

The fact that only the "current" thread remains
means any locks held by other threads will never be released. Python solves
this for `os.fork` by acquiring the locks it uses internally before
the fork, and releasing them afterwards. In addition, it resets any
`lock-objects` in the child. When extending or embedding Python, there
is no way to inform Python of additional (non-Python) locks that need to be
acquired before or reset after a fork. OS facilities such as
`pthread_atfork` would need to be used to accomplish the same thing.
Additionally, when extending or embedding Python, calling `fork`
directly rather than through `os.fork` (and returning to or calling
into Python) may result in a deadlock by one of Python's internal locks
being held by a thread that is defunct after the fork.
`PyOS_AfterFork_Child` tries to reset the necessary locks, but is not
always able to.

The fact that all other threads go away also means that CPython's
runtime state there must be cleaned up properly, which `os.fork`
does.  This means finalizing all other `PyThreadState` objects
belonging to the current interpreter and all other
`PyInterpreterState` objects.  Due to this and the special
nature of the `"main" interpreter`,
`fork` should only be called in that interpreter's "main"
thread, where the CPython global runtime was originally initialized.
The only exception is if `exec` will be called immediately
after.

---
Source: Python documentation, https://docs.python.org/3/c-api/threads.html. Licence: PSF License 2, examples 0BSD.
