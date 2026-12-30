# Coroutines and tasks: Task groups

Task groups combine a task creation API with a convenient
and reliable way to wait for all tasks in the group to finish.

**`TaskGroup()`**

   An `asynchronous context manager`
   holding a group of tasks.
   Tasks can be added to the group using `create_task`.
   All tasks are awaited when the context manager exits.

   New in version 3.11

   **`create_task(coro, *, name=None, context=None, eager_start=None, **kwargs)`**

      Create a task in this task group.
      The signature matches that of `asyncio.create_task`.
      If the task group is inactive (e.g. not yet entered,
      already finished, or in the process of shutting down),
      we will close the given `coro` and raise `RuntimeError`.

      Changed in version 3.13

         Close the given coroutine if the task group is not active.

      Changed in version 3.14

         Passes on all *kwargs* to `loop.create_task`

   **`cancel()`**

      Cancel the task group.  This is a non-exceptional, early exit of the
      task group's lifetime -- useful once the group's goal has been met or
      its services no longer needed.

      `asyncio.Task.cancel` will be called on any tasks in the group that
      aren't yet done, as well as the parent (body) of the group.  The task group
      context manager will exit *without* `asyncio.CancelledError` being raised.

      If `cancel` is called before entering the task group, the group will be
      cancelled upon entry.  This is useful for patterns where one piece of
      code passes an unused `asyncio.TaskGroup` instance to another in order to have
      the ability to cancel anything run within the group.

      `cancel` is idempotent and may be called after the task group has
      already exited.

      Some ways to use `cancel`:

      * call it from the task group body based on some condition or event
      * pass the task group instance to child tasks via `create_task`, allowing a child
        task to conditionally cancel the entire group
      * pass the task group instance or bound `cancel` method to some other task *before*
        opening the task group, allowing remote cancellation

      New in version 3.15

Example:

```python
async def main():
    async with asyncio.TaskGroup() as tg:
        task1 = tg.create_task(some_coro(...))
        task2 = tg.create_task(another_coro(...))
    print(f"Both tasks have completed now: {task1.result()}, {task2.result()}")
```

A few points to keep in mind when using task groups:

* The `async with` statement will wait for all tasks in the group
  to finish.  While waiting, new tasks may still be added to the group
  (for example, by passing `tg` into one of the coroutines and
  calling `tg.create_task()` in that coroutine); once the last task
  has finished and the `async with` block is exited, no new tasks
  may be added.

* Termination of the entire task group may be requested with
  `tg.cancel()`, based on some condition.

* If the group is shut down (e.g. because another task failed) before
  a newly created task has started running, the task is cancelled
  without its coroutine executing at all, not even to its first
  `await`.  To guarantee that the coroutine starts, create the task
  eagerly with `eager_start=True` or use
  `asyncio.eager_task_factory`.  For example:

```python
async def job():
    print("job started")  # never printed
    try:
        await asyncio.sleep(1)
    finally:
        print("job cleaned up")  # never printed

async def main():
    async with asyncio.TaskGroup() as tg:
        tg.create_task(job())
        raise RuntimeError  # shuts down the group before job() runs
```

  With `tg.create_task(job(), eager_start=True)`, `job()` runs up
  to the `await`, is cancelled there, and both messages are printed.

When any of the tasks belonging to the group fails with an exception
other than `asyncio.CancelledError` (or the body of the
`async with` statement exits with an exception, which is treated
the same way):

* The first time this happens, the remaining tasks in the group are
  cancelled and then waited for, and no further tasks can be added to
  the group.  If the body of the `async with` statement is still
  active (i.e., `object.__aexit__` hasn't been called yet),
  the task directly containing the `async with` statement is also
  cancelled.  The resulting `asyncio.CancelledError` will
  interrupt an `await`, but it will not bubble out of the containing
  `async with` statement.

* Once all tasks have finished, the non-cancellation exceptions --
  including the exception the body exited with, unless it is
  `asyncio.CancelledError` -- are combined in an
  `ExceptionGroup` or `BaseExceptionGroup`
  (as appropriate; see their documentation), which is then raised.

* Some exceptions are treated specially: if any task fails with
  `KeyboardInterrupt` or `SystemExit`, the task group still
  cancels the remaining tasks and waits for them, but then the initial
  `KeyboardInterrupt` or `SystemExit` is re-raised instead
  of `ExceptionGroup` or `BaseExceptionGroup`.
  Additionally, if the body of the `async with` statement raises
  `GeneratorExit` and none of the other tasks raise exceptions
  that would be reported, the `GeneratorExit` is re-raised.

Task groups are careful not to mix up the internal cancellation used
to "wake up" their `object.__aexit__` with cancellation
requests for the task in which they are running made by other parties.
In particular, when one task group is syntactically nested in another,
and both experience an exception in one of their child tasks
simultaneously, the inner task group will process its exceptions, and
then the outer task group will receive another cancellation and
process its own exceptions.

In the case where a task group is cancelled externally and also must
raise an `ExceptionGroup`, it will call the parent task's
`asyncio.Task.cancel` method.  This ensures that a
`asyncio.CancelledError` will be raised at the next
`await`, so the cancellation is not lost.  Task groups also
preserve the cancellation count reported by
`asyncio.Task.cancelling`.

Changed in version 3.13

   Improved handling of simultaneous internal and external cancellations
   and correct preservation of cancellation counts.

Changed in version 3.15

   Addition of the special case for `GeneratorExit`.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-task.html. Licence: PSF License 2, examples 0BSD.
