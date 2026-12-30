# Developing with asyncio: Concurrency and Multithreading

An event loop runs in a thread (typically the main thread) and executes
all callbacks and Tasks in its thread.  While a Task is running in the
event loop, no other Tasks can run in the same thread.  When a Task
executes an `await` expression, the running Task gets suspended, and
the event loop executes the next Task.

To schedule a `callback` from another OS thread, the
`loop.call_soon_threadsafe` method should be used. Example:

```python
loop.call_soon_threadsafe(callback, *args)
```

Almost all asyncio objects are not thread safe, which is typically
not a problem unless there is code that works with them from outside
of a Task or a callback.  If there's a need for such code to call a
low-level asyncio API, the `loop.call_soon_threadsafe` method
should be used, e.g.:

```python
loop.call_soon_threadsafe(fut.cancel)
```

An event loop should not be shared across threads.  For example,
creating a task with `loop.create_task` in one thread and then
running the loop in another thread is not supported.  See
`asyncio-threading` for more details.

To schedule a coroutine object from a different OS thread, the
`run_coroutine_threadsafe` function should be used. It returns a
`concurrent.futures.Future` to access the result:

```python
async def coro_func():
     return await asyncio.sleep(1, 42)

# Later in another OS thread:

future = asyncio.run_coroutine_threadsafe(coro_func(), loop)
# Wait for the result:
result = future.result()
```

To handle signals the event loop must be
run in the main thread.

The `loop.run_in_executor` method can be used with a
`concurrent.futures.ThreadPoolExecutor` or
`concurrent.futures.InterpreterPoolExecutor` to execute
blocking code in a different OS thread without blocking the OS thread
that the event loop runs in.

There is currently no way to schedule coroutines or callbacks directly
from a different process (such as one started with
`multiprocessing`). The `asyncio-event-loop-methods`
section lists APIs that can read from pipes and watch file descriptors
without blocking the event loop. In addition, asyncio's
`Subprocess` APIs provide a way to start a
process and communicate with it from the event loop. Lastly, the
aforementioned `loop.run_in_executor` method can also be used
with a `concurrent.futures.ProcessPoolExecutor` to execute
code in a different process.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-dev.html. Licence: PSF License 2, examples 0BSD.
