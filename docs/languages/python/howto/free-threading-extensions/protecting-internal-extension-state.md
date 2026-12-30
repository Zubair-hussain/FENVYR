# C API extension support for free threading: Protecting Internal Extension State

Your extension may have internal state that was previously protected by the
GIL.  You may need to add locking to protect this state.  The approach will
depend on your extension, but some common patterns include:

* **Caches**: global caches are a common source of shared state.  Consider
  using a lock to protect the cache or disabling it in the free-threaded build
  if the cache is not critical for performance.
* **Global State**: global state may need to be protected by a lock or moved
  to thread local storage. C11 and C++11 provide the `thread_local` or
  `_Thread_local` for
  [thread-local storage](https://en.cppreference.com/w/c/language/storage_duration).

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-extensions.html. Licence: PSF License 2, examples 0BSD.
