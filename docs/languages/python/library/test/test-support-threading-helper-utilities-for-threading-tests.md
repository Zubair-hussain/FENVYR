# test --- Regression tests package for Python: test.support.threading_helper --- Utilities for threading tests

**`test.support.threading_helper`**

The `test.support.threading_helper` module provides support for threading tests.

New in version 3.10

**`join_thread(thread, timeout=None)`**

   Join a *thread* within *timeout*.  Raise an `AssertionError` if thread
   is still alive after *timeout* seconds.

**`reap_threads`**

   Decorator to ensure the threads are cleaned up even if the test fails.

**`start_threads(threads, unlock=None)`**

   Context manager to start *threads*, which is a sequence of threads.
   *unlock* is a function called after the threads are started, even if an
   exception was raised; an example would be `threading.Event.set`.
   `start_threads` will attempt to join the started threads upon exit.

**`threading_cleanup(*original_values)`**

   Cleanup up threads not specified in *original_values*.  Designed to emit
   a warning if a test leaves running threads in the background.

**`threading_setup()`**

   Return current thread count and copy of dangling threads.

**`wait_threads_exit(timeout=None)`**

   Context manager to wait until all threads created in the `with` statement
   exit.

**`catch_threading_exception()`**

   Context manager catching `threading.Thread` exception using
   `threading.excepthook`.

   Attributes set when an exception is caught:

   * `exc_type`
   * `exc_value`
   * `exc_traceback`
   * `thread`

   See `threading.excepthook` documentation.

   These attributes are deleted at the context manager exit.

   Usage:

```python
with threading_helper.catch_threading_exception() as cm:
    # code spawning a thread which raises an exception
    ...

    # check the thread exception, use cm attributes:
    # exc_type, exc_value, exc_traceback, thread
    ...

# exc_type, exc_value, exc_traceback, thread attributes of cm no longer
# exists at this point
# (to avoid reference cycles)
```

   New in version 3.8

**`run_concurrently(worker_func, nthreads, args=(), kwargs={})`**

    Run the worker function concurrently in multiple threads.
    Re-raises an exception if any thread raises one, after all threads have
    finished.

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
