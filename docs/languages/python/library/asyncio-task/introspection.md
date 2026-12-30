# Coroutines and tasks: Introspection

**`current_task(loop=None)`**

   Return the currently running `Task` instance, or `None` if
   no task is running.

   If *loop* is `None` `get_running_loop` is used to get
   the current loop.

   New in version 3.7

**`all_tasks(loop=None)`**

   Return a set of not yet finished `Task` objects run by
   the loop.

   If *loop* is `None`, `get_running_loop` is used for getting
   current loop.

   New in version 3.7

**`iscoroutine(obj)`**

   Return `True` if *obj* is a coroutine object.

   New in version 3.4

   Changed in version 3.12
      Generator-based coroutines are no longer supported, and `False`
      is returned for them.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-task.html. Licence: PSF License 2, examples 0BSD.
