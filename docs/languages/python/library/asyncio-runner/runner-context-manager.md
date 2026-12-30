# Runners: Runner context manager

**`Runner(*, debug=None, loop_factory=None, eager_tasks=False)`**

   A context manager that simplifies *multiple* async function calls in the same
   context.

   Sometimes several top-level async functions should be called in the same `event
   loop` and `contextvars.Context`.

   If *debug* is `True`, the event loop will be run in debug mode. `False` disables
   debug mode explicitly. `None` is used to respect the global
   `asyncio-debug-mode` settings.

   *loop_factory* could be used for overriding the loop creation.
   It is the responsibility of the *loop_factory* to set the created loop as the
   current one. By default `asyncio.new_event_loop` is used and set as
   current event loop with `asyncio.set_event_loop` if *loop_factory* is `None`.

   If *eager_tasks* is `True`, the created loop is configured to use
   `eager-task-factory` by default.

   Basically, `asyncio.run` example can be rewritten with the runner usage:

```python
async def main():
    await asyncio.sleep(1)
    print('hello')

with asyncio.Runner() as runner:
    runner.run(main())
```

   **Note:**

      Users concerned about performance are encouraged to experiment with
      `eager_tasks=True` in their code.

   New in version 3.11

   Changed in version 3.16

      Added *eager_tasks* parameter.

   **`run(coro, *, context=None)`**

      Execute *coro* in the embedded event loop.

      The argument can be any awaitable object.

      If the argument is a coroutine, it is wrapped in a Task.

      An optional keyword-only *context* argument allows specifying a
      custom `contextvars.Context` for the code to run in.
      The runner's default context is used if context is `None`.

      Returns the awaitable's result or raises an exception.

      This function cannot be called when another asyncio event loop is
      running in the same thread.

      Changed in version 3.14

         *coro* can be any awaitable object.

   **`close()`**

      Close the runner.

      Cancel the tasks which are still running, finalize asynchronous generators,
      shutdown default executor, close the event loop
      and release embedded `contextvars.Context`.

   **`get_loop()`**

      Return the event loop associated with the runner instance.

   **Note:**

      `Runner` uses the lazy initialization strategy, its constructor doesn't
      initialize underlying low-level structures.

      Embedded *loop* and *context* are created at the `with` body entering
      or the first call of `run` or `get_loop`.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-runner.html. Licence: PSF License 2, examples 0BSD.
