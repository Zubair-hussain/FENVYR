# Coroutines and tasks: Shielding from cancellation

Protect an `awaitable object`
   from being `cancelled`.

   If *arg* is a coroutine it is automatically scheduled as a Task.

   The statement:

```python
task = asyncio.create_task(something())
res = await shield(task)
```

   is equivalent to:

```python
res = await something()
```

   *except* that if the coroutine containing it is cancelled, the
   Task running in `something()` is not cancelled.  From the point
   of view of `something()`, the cancellation did not happen.
   Although its caller is still cancelled, so the "await" expression
   still raises a `CancelledError`.

   If `something()` is cancelled by other means (i.e. from within
   itself) that would also cancel `shield()`.

   If it is desired to completely ignore cancellation (not recommended)
   the `shield()` function should be combined with a try/except
   clause and a call to `Task.uncancel`, as follows:

```python
task = asyncio.create_task(something())
try:
    res = await shield(task)
except CancelledError:
    asyncio.current_task().uncancel()
    res = None
```

   See `asyncio-cancellation` for why suppressing cancellation
   is discouraged.

   **Important:**

      Save a reference to tasks passed to this function, to avoid
      a task disappearing mid-execution. The event loop only keeps
      weak references to tasks. A task that isn't referenced elsewhere
      may get garbage collected at any time, even before it's done.

   Changed in version 3.10
      Removed the *loop* parameter.

   Changed in version 3.14
      Raises `RuntimeError` if *arg* is not a Future-like object
      and there is no current event loop.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-task.html. Licence: PSF License 2, examples 0BSD.
