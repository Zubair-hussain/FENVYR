# Coroutines and tasks: Waiting primitives

**`wait(fs, *, timeout=None, return_when=ALL_COMPLETED)`**

   Run `asyncio.Future` and `asyncio.Task` instances in the *fs*
   iterable concurrently and block until the condition specified
   by *return_when*.

   The *fs* iterable must not be empty.

   Returns two sets of Tasks/Futures: `(done, pending)`.

   Usage:

```python
done, pending = await asyncio.wait(fs)
```

   *timeout* (a float or int), if specified, can be used to control
   the maximum number of seconds to wait before returning.

   Note that this function does not raise `TimeoutError`.
   Futures or Tasks that aren't done when the timeout occurs are simply
   returned in the second set.

   *return_when* indicates when this function should return.  It must
   be one of the following constants:

      * - Constant
        - Description

      * - .. data:: FIRST_COMPLETED
        - The function will return when any future finishes or is cancelled.

      * - .. data:: FIRST_EXCEPTION
        - The function will return when any future finishes by raising an
          exception. If no future raises an exception
          then it is equivalent to `ALL_COMPLETED`.

      * - .. data:: ALL_COMPLETED
        - The function will return when all futures finish or are cancelled.

   Unlike `asyncio.wait_for`, `wait()` does not cancel the
   futures when a timeout occurs.

   If `wait()` is cancelled, the futures in *fs* are not cancelled
   and continue to run.

   Changed in version 3.10
      Removed the *loop* parameter.

   Changed in version 3.11
      Passing coroutine objects to `wait()` directly is forbidden.

   Changed in version 3.12
      Added support for generators yielding tasks.

   Changed in version 3.16
      Raises `ValueError` if *timeout* is `math.nan`.

**`as_completed(fs, *, timeout=None)`**

   Run `awaitable objects` in the *fs* iterable
   concurrently. The returned object can be iterated to obtain the results
   of the awaitables as they finish.

   The object returned by `as_completed()` can be iterated as an
   `asynchronous iterator` or a plain `iterator`. When asynchronous
   iteration is used, the originally-supplied awaitables are yielded if they
   are tasks or futures. This makes it easy to correlate previously-scheduled
   tasks with their results. Example:

```python
ipv4_connect = create_task(open_connection("127.0.0.1", 80))
ipv6_connect = create_task(open_connection("::1", 80))
tasks = [ipv4_connect, ipv6_connect]

async for earliest_connect in as_completed(tasks):
    # earliest_connect is done. The result can be obtained by
    # awaiting it or calling earliest_connect.result()
    reader, writer = await earliest_connect

    if earliest_connect is ipv6_connect:
        print("IPv6 connection established.")
    else:
        print("IPv4 connection established.")
```

   During asynchronous iteration, implicitly-created tasks will be yielded for
   supplied awaitables that aren't tasks or futures.

   When used as a plain iterator, each iteration yields a new coroutine that
   returns the result or raises the exception of the next completed awaitable.
   This pattern is compatible with Python versions older than 3.13:

```python
ipv4_connect = create_task(open_connection("127.0.0.1", 80))
ipv6_connect = create_task(open_connection("::1", 80))
tasks = [ipv4_connect, ipv6_connect]

for next_connect in as_completed(tasks):
    # next_connect is not one of the original task objects. It must be
    # awaited to obtain the result value or raise the exception of the
    # awaitable that finishes next.
    reader, writer = await next_connect
```

   A `TimeoutError` is raised if the timeout occurs before all awaitables
   are done. This is raised by the `async for` loop during asynchronous
   iteration or by the coroutines yielded during plain iteration.

   `as_completed()` does not cancel the tasks running the supplied
   awaitables: if a timeout occurs or the iteration is cancelled, the
   remaining tasks continue to run.

   Changed in version 3.10
      Removed the *loop* parameter.

   Changed in version 3.14
      Raises `RuntimeError` if there is no current event loop.

   Changed in version 3.12
      Added support for generators yielding tasks.

   Changed in version 3.13
      The result can now be used as either an `asynchronous iterator`
      or as a plain `iterator` (previously it was only a plain iterator).

   Changed in version 3.16
      Raises `ValueError` if *timeout* is `math.nan`.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-task.html. Licence: PSF License 2, examples 0BSD.
