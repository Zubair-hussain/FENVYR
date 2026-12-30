# Coroutines and tasks: Eager task factory

**`eager_task_factory(loop, coro, *, name=None, context=None)`**

    A task factory for eager task execution.

    When using this factory (via `loop.set_task_factory(asyncio.eager_task_factory)`),
    coroutines begin execution synchronously during `Task` construction.
    Tasks are only scheduled on the event loop if they block.
    This can be a performance improvement as the overhead of loop scheduling
    is avoided for coroutines that complete synchronously.

    A common example where this is beneficial is coroutines which employ
    caching or memoization to avoid actual I/O when possible.

    **Note:**

        Immediate execution of the coroutine is a semantic change.
        If the coroutine returns or raises, the task is never scheduled
        to the event loop. If the coroutine execution blocks, the task is
        scheduled to the event loop. This change may introduce behavior
        changes to existing applications. For example,
        the application's task execution order is likely to change.

        During the eager step, call graph introspection reports the creating
        task as an awaiter, even for a plain `create_task` call.
        This relationship is removed when the eager step finishes.

    New in version 3.12

**`create_eager_task_factory(custom_task_constructor)`**

    Create an eager task factory, similar to `eager_task_factory`,
    using the provided *custom_task_constructor* when creating a new task instead
    of the default `Task`.

    *custom_task_constructor* must be a *callable* with the signature matching
    the signature of `Task.__init__`.
    The callable must return a `asyncio.Task`-compatible object.

    This function returns a *callable* intended to be used as a task factory of an
    event loop via `loop.set_task_factory(factory)`).

    New in version 3.12

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-task.html. Licence: PSF License 2, examples 0BSD.
