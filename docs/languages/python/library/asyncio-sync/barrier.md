# Synchronization Primitives: Barrier

**`Barrier(parties)`**

   A barrier object.  Not thread-safe.

   A barrier is a simple synchronization primitive that allows to block until
   *parties* number of tasks are waiting on it.
   Tasks can wait on the `Barrier.wait` method and would be blocked until
   the specified number of tasks end up waiting on `Barrier.wait`.
   At that point all of the waiting tasks would unblock simultaneously.

   `async with` can be used as an alternative to awaiting on
   `Barrier.wait`.

   The barrier can be reused any number of times.

   Example:

```python
async def example_barrier():
   # barrier with 3 parties
   b = asyncio.Barrier(3)

   # create 2 new waiting tasks
   asyncio.create_task(b.wait())
   asyncio.create_task(b.wait())

   await asyncio.sleep(0)
   print(b)

   # The third .wait() call passes the barrier
   await b.wait()
   print(b)
   print("barrier passed")

   await asyncio.sleep(0)
   print(b)

asyncio.run(example_barrier())
```

   Result of this example is:

```python
<asyncio.locks.Barrier object at 0x... [filling, waiters:2/3]>
<asyncio.locks.Barrier object at 0x... [draining, waiters:0/3]>
barrier passed
<asyncio.locks.Barrier object at 0x... [filling, waiters:0/3]>
```

   New in version 3.11

   **`wait()`**

      Pass the barrier. When all the tasks party to the barrier have called
      this function, they are all unblocked simultaneously.

      When a waiting or blocked task in the barrier is cancelled,
      this task exits the barrier which stays in the same state.
      If the state of the barrier is "filling", the number of waiting task
      decreases by 1.

      The return value is an integer in the range of 0 to `parties-1`, different
      for each task. This can be used to select a task to do some special
      housekeeping, e.g.:

```python
...
async with barrier as position:
   if position == 0:
      # Only one task prints this
      print('End of *draining phase*')
```

      This method may raise a `BrokenBarrierError` exception if the
      barrier is broken or reset while a task is waiting.
      It could raise a `CancelledError` if a task is cancelled.

   **`reset()`**

      Return the barrier to the default, empty state.  Any tasks waiting on it
      will receive the `BrokenBarrierError` exception.

      If a barrier is broken it may be better to just leave it and create a new one.

   **`abort()`**

      Put the barrier into a broken state.  This causes any active or future
      calls to `Barrier.wait` to fail with the `BrokenBarrierError`.
      Use this for example if one of the tasks needs to abort, to avoid infinite
      waiting tasks.

   **`parties`**

      The number of tasks required to pass the barrier.

   **`n_waiting`**

      The number of tasks currently waiting in the barrier while filling.

   **`broken`**

      A boolean that is `True` if the barrier is in the broken state.

**`BrokenBarrierError`**

   This exception, a subclass of `RuntimeError`, is raised when the
   `Barrier` object is reset or broken.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-sync.html. Licence: PSF License 2, examples 0BSD.
