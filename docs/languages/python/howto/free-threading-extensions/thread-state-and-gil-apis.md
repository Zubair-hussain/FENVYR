# C API extension support for free threading: Thread State and GIL APIs

Python provides a set of functions and macros to manage thread state and the
GIL, such as:

* `PyThreadState_Ensure`, `PyThreadState_EnsureFromView`,
  and `PyThreadState_Release`
* `PyGILState_Ensure` and `PyGILState_Release`
* `PyEval_SaveThread` and `PyEval_RestoreThread`
* `Py_BEGIN_ALLOW_THREADS` and `Py_END_ALLOW_THREADS`

These functions should still be used in the free-threaded build to manage
thread state even when the `GIL` is disabled.  For example, if you
create a thread outside of Python, you must call `PyThreadState_Ensure`
before calling into the Python API to ensure that the thread has a valid
Python thread state.

You should continue to call `PyEval_SaveThread` or
`Py_BEGIN_ALLOW_THREADS` around blocking operations, such as I/O or
lock acquisitions, to allow other threads to run the
`cyclic garbage collector`.

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-extensions.html. Licence: PSF License 2, examples 0BSD.
