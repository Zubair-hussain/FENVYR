# Synchronization Primitives: Condition

**`Condition(lock=None)`**

   A Condition object.  Not thread-safe.

   An asyncio condition primitive can be used by a task to wait for
   some event to happen and then get exclusive access to a shared
   resource.

   In essence, a Condition object combines the functionality
   of an `Event` and a `Lock`.  It is possible to have
   multiple Condition objects share one Lock, which allows coordinating
   exclusive access to a shared resource between different tasks
   interested in particular states of that shared resource.

   The optional *lock* argument must be a `Lock` object or
   `None`.  In the latter case a new Lock object is created
   automatically.

   Changed in version 3.10
      Removed the *loop* parameter.

   The preferred way to use a Condition is an `async with`
   statement:

```python
cond = asyncio.Condition()

# ... later
async with cond:
    await cond.wait()
```

   which is equivalent to:

```python
cond = asyncio.Condition()

# ... later
await cond.acquire()
try:
    await cond.wait()
finally:
    cond.release()
```

   **`acquire()`**

      Acquire the underlying lock.

      This method waits until the underlying lock is *unlocked*,
      sets it to *locked* and returns `True`.

   **`notify(n=1)`**

      Wake up *n* tasks (1 by default) waiting on this
      condition.  If fewer than *n* tasks are waiting they are all awakened.

      The lock must be acquired before this method is called and
      released shortly after.  If called with an *unlocked* lock
      a `RuntimeError` error is raised.

   **`locked()`**

      Return `True` if the underlying lock can not be acquired immediately.

      Changed in version 3.16
         Also return `True` if the lock is *unlocked* but other tasks are
         waiting to acquire it.

   **`notify_all()`**

      Wake up all tasks waiting on this condition.

      This method acts like `notify`, but wakes up all waiting
      tasks.

      The lock must be acquired before this method is called and
      released shortly after.  If called with an *unlocked* lock
      a `RuntimeError` error is raised.

   **`release()`**

      Release the underlying lock.

      When invoked on an unlocked lock, a `RuntimeError` is
      raised.

   **`wait()`**

      Wait until notified.

      If the calling task has not acquired the lock when this method is
      called, a `RuntimeError` is raised.

      This method releases the underlying lock, and then blocks until
      it is awakened by a `notify` or `notify_all` call.
      Once awakened, the Condition re-acquires its lock and this method
      returns `True`.

      Note that a task *may* return from this call spuriously,
      which is why the caller should always re-check the state
      and be prepared to `Condition.wait` again. For this reason, you may
      prefer to use `Condition.wait_for` instead.

   **`wait_for(predicate)`**

      Wait until a predicate becomes *true*.

      The predicate must be a callable which result will be
      interpreted as a boolean value.  The method will repeatedly
      `Condition.wait` until the predicate evaluates to *true*. The final value is the
      return value.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-sync.html. Licence: PSF License 2, examples 0BSD.
