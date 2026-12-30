# Runners: Running an asyncio Program

**`run(coro, *, debug=None, loop_factory=None, eager_tasks=False)`**

   Execute *coro* in an asyncio event loop and return the result.

   The argument can be any awaitable object.

   This function runs the awaitable, taking care of managing the
   asyncio event loop, *finalizing asynchronous generators*, and
   closing the executor.  The tasks which are still running when the
   awaitable completes are `cancelled`.

   This function cannot be called when another asyncio event loop is
   running in the same thread.

   If *debug* is `True`, the event loop will be run in debug mode. `False` disables
   debug mode explicitly. `None` is used to respect the global
   `asyncio-debug-mode` settings.

   If *loop_factory* is not `None`, it is used to create a new event loop;
   otherwise `asyncio.new_event_loop` is used. The loop is closed at the end.
   This function should be used as a main entry point for asyncio programs,
   and should ideally only be called once. It is recommended to use
   *loop_factory* to configure the event loop.

   If *eager_tasks* is `True`, the created loop is configured to use
   `eager-task-factory` by default.

   The executor is given a timeout duration of 5 minutes to shutdown.
   If the executor hasn't finished within that duration, a warning is
   emitted and the executor is closed.

   **Note:**

      Users concerned about performance are encouraged to experiment with
      `eager_tasks=True` in their code.

   Example:

```python
async def main():
    await asyncio.sleep(1)
    print('hello')

asyncio.run(main())
```

   New in version 3.7

   Changed in version 3.9
      Updated to use `loop.shutdown_default_executor`.

   Changed in version 3.10

      *debug* is `None` by default to respect the global debug mode settings.

   Changed in version 3.12

      Added *loop_factory* parameter.

   Changed in version 3.14

      *coro* can be any awaitable object.

   Changed in version 3.16

      Added *eager_tasks* parameter.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-runner.html. Licence: PSF License 2, examples 0BSD.
