# Coroutines and tasks: Running in threads

**`to_thread(func, /, *args, **kwargs)`**

   Asynchronously run function *func* in a separate thread.

   Any \*args and \*\*kwargs supplied for this function are directly passed
   to *func*. Also, the current `contextvars.Context` is propagated,
   allowing context variables from the event loop thread to be accessed in the
   separate thread.

   Return a coroutine that can be awaited to get the eventual result of *func*.

   This coroutine function is primarily intended to be used for executing
   `I/O-bound` functions/methods that would otherwise block
   the event loop if
   they were run in the main thread. For example:

```python
def blocking_io():
    print(f"start blocking_io at {time.strftime('%X')}")
    # Note that time.sleep() can be replaced with any blocking
    # I/O-bound operation, such as file operations.
    time.sleep(1)
    print(f"blocking_io complete at {time.strftime('%X')}")

async def main():
    print(f"started main at {time.strftime('%X')}")

    await asyncio.gather(
        asyncio.to_thread(blocking_io),
        asyncio.sleep(1))

    print(f"finished main at {time.strftime('%X')}")

asyncio.run(main())

# Expected output:
#
# started main at 19:50:53
# start blocking_io at 19:50:53
# blocking_io complete at 19:50:54
# finished main at 19:50:54
```

   Directly calling `blocking_io()` in any coroutine would block the event loop
   for its duration, resulting in an additional 1 second of run time. Instead,
   by using `asyncio.to_thread()`, we can run it in a separate thread without
   blocking the event loop.

   **Note:**

      `asyncio.to_thread()` lets the event loop keep running while *func*
      runs in another thread. With the `GIL` enabled, the two threads
      take turns running Python code, and a thread running a `CPU-bound` function slows
      the event loop down. The event loop is not slowed down while the
      function is in a call that releases the GIL, which long-running calls
      into `native code` often do. With the GIL disabled on the
      `free-threaded build`, the two threads do not have to take
      turns, and several CPU-bound functions can make progress in
      `parallel` with the event loop. Also see the
      interpreter pool example in `loop.run_in_executor()`, which shows how to run CPU-bound code
      using `subinterpreters` in parallel with the
      event loop.

   New in version 3.9

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-task.html. Licence: PSF License 2, examples 0BSD.
