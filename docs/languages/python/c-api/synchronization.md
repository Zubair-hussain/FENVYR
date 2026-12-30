# Synchronization primitives

The C-API provides a basic mutual exclusion lock.

**`PyMutex`**

   A mutual exclusion lock.  The `PyMutex` should be initialized to
   zero to represent the unlocked state.  For example:

```python
PyMutex mutex = {0};
```

   Instances of `PyMutex` should not be copied or moved.  Both the
   contents and address of a `PyMutex` are meaningful, and it must
   remain at a fixed, writable location in memory.

   **Note:**

      A `PyMutex` currently occupies one byte, but the size should be
      considered unstable.  The size may change in future Python releases
      without a deprecation period.

   New in version 3.13

**`void PyMutex_Lock(PyMutex *m)`**

   Lock mutex *m*.  If another thread has already locked it, the calling
   thread will block until the mutex is unlocked.  While blocked, the thread
   will temporarily detach the `thread state` if one exists.

   New in version 3.13

**`void PyMutex_Unlock(PyMutex *m)`**

   Unlock mutex *m*. The mutex must be locked --- otherwise, the function will
   issue a fatal error.

   New in version 3.13

**`int PyMutex_IsLocked(PyMutex *m)`**

   Returns non-zero if the mutex *m* is currently locked, zero otherwise.

   **Note:**

      This function is intended for use in assertions and debugging only and
      should not be used to make concurrency control decisions, as the lock
      state may change immediately after the check.

   New in version 3.14

---
Source: Python documentation, https://docs.python.org/3/c-api/synchronization.html. Licence: PSF License 2, examples 0BSD.
