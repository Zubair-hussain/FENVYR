# Extending: Task lifetime support

A third-party task implementation should call the following functions
to keep its tasks visible to `asyncio.all_tasks` and
`asyncio.current_task`. These functions are internal APIs, as
indicated by the leading underscore in their names, and they are only
meant to be called by task implementations:

**Note:**

   These functions are not thread-safe. They should only be called from
   the thread which runs the event loop of the task, and they should not
   be called for the same task from multiple threads.

**`_register_task(task)`**

   Register *task* as a task managed by asyncio.

   It should be called from the constructor of the task.

**`_unregister_task(task)`**

   Unregister *task* from the internal structures of asyncio.

   It should be called when the task is about to finish.

**`_enter_task(loop, task)`**

   Set *task* as the current task of *loop*.

   It should be called just before running a step of the coroutine using
   `coroutine.send` or `coroutine.throw`.

**`_leave_task(loop, task)`**

   Reset the current task of *loop* from *task* back to `None`.

   Call the function just after `coroutine.send` or `coroutine.throw`
   execution.

To be visible in the `async call graph`, a third party
task implementation should also call `future_add_to_awaited_by` and
`future_discard_from_awaited_by` when it starts and stops waiting on
a future.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-extending.html. Licence: PSF License 2, examples 0BSD.
