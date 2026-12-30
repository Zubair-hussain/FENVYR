# Coroutines and tasks: Timeouts

**`timeout(delay)`**

    Return an `asynchronous context manager`
    that can be used to limit the amount of time spent waiting on
    something.

    *delay* can either be `None`, or a float/int number of
    seconds to wait. If *delay* is `None`, no time limit will
    be applied; this can be useful if the delay is unknown when
    the context manager is created.

    In either case, the context manager can be rescheduled after
    creation using `Timeout.reschedule`.

    Example:

```python
async def main():
    async with asyncio.timeout(10):
        await long_running_task()
```

    If `long_running_task` takes more than 10 seconds to complete,
    the context manager will cancel the current task and handle
    the resulting `asyncio.CancelledError` internally, transforming it
    into a `TimeoutError` which can be caught and handled.

    **Note:**

      The `asyncio.timeout` context manager is what transforms
      the `asyncio.CancelledError` into a `TimeoutError`,
      which means the `TimeoutError` can only be caught
      *outside* of the context manager.

    Example of catching `TimeoutError`:

```python
async def main():
    try:
        async with asyncio.timeout(10):
            await long_running_task()
    except TimeoutError:
        print("The long operation timed out, but we've handled it.")

    print("This statement will run regardless.")
```

    The context manager produced by `asyncio.timeout` can be
    rescheduled to a different deadline and inspected.

    **`Timeout(when)`**

       An `asynchronous context manager`
       for cancelling overdue coroutines.

       Prefer using `asyncio.timeout` or `asyncio.timeout_at`
       rather than instantiating `Timeout` directly.

       `when` should be an absolute time at which the context should time out,
       as measured by the event loop's clock:

       - If `when` is `None`, the timeout will never trigger.
       - If `when < loop.time()`, the timeout will trigger on the next
         iteration of the event loop.

       **`when() -> float | None`**

          Return the current deadline, or `None` if the current
          deadline is not set.

       **`reschedule(when: float | None)`**

          Reschedule the timeout.

       **`expired() -> bool`**

          Return whether the context manager has exceeded its deadline
          (expired).

    Example:

```python
async def main():
    try:
        # We do not know the timeout when starting, so we pass ``None``.
        async with asyncio.timeout(None) as cm:
            # We know the timeout now, so we reschedule it.
            new_deadline = get_running_loop().time() + 10
            cm.reschedule(new_deadline)

            await long_running_task()
    except TimeoutError:
        pass

    if cm.expired():
        print("Looks like we haven't finished on time.")
```

    Timeout context managers can be safely nested.

    New in version 3.11

    Changed in version 3.16
       Raises `ValueError` if *delay* is `math.nan`.

**`timeout_at(when)`**

   Similar to `asyncio.timeout`, except *when* is the absolute time
   to stop waiting, or `None`.

   Example:

```python
async def main():
    loop = get_running_loop()
    deadline = loop.time() + 20
    try:
        async with asyncio.timeout_at(deadline):
            await long_running_task()
    except TimeoutError:
        print("The long operation timed out, but we've handled it.")

    print("This statement will run regardless.")
```

   New in version 3.11

   Changed in version 3.16
      Raises `ValueError` if *when* is `math.nan`.

**`wait_for(fut, timeout)`**

   Wait for the *fut* `awaitable`
   to complete with a timeout.

   *timeout* can either be `None` or a float or int number of seconds
   to wait for.  If *timeout* is `None`, block until the future
   completes.

   If a timeout occurs, it cancels *fut* and raises `TimeoutError`.

   To prevent *fut* from being cancelled, wrap it in `shield`.

   The function will wait until the future is actually cancelled,
   so the total wait time may exceed the *timeout*. If an exception
   happens during cancellation, it is propagated.

   If the wait is cancelled, the future *fut* is also cancelled.

   Example:

```python
async def eternity():
    # Sleep for one hour
    await asyncio.sleep(3600)
    print('yay!')

async def main():
    # Wait for at most 1 second
    try:
        await asyncio.wait_for(eternity(), timeout=1.0)
    except TimeoutError:
        print('timeout!')

asyncio.run(main())

# Expected output:
#
#     timeout!
```

   Changed in version 3.7
      When *fut* is cancelled due to a timeout, `wait_for` waits
      for *fut* to be cancelled.  Previously, it raised
      `TimeoutError` immediately.

   Changed in version 3.10
      Removed the *loop* parameter.

   Changed in version 3.11
      Raises `TimeoutError` instead of `asyncio.TimeoutError`.

   Changed in version 3.12
      Implemented using `asyncio.timeout`, a coroutine passed as *fut*
      is no longer wrapped in a `Task` when *timeout* is positive.

   Changed in version 3.16
      Raises `ValueError` if *timeout* is `math.nan`.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-task.html. Licence: PSF License 2, examples 0BSD.
