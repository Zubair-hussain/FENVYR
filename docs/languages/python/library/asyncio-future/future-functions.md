# Futures: Future Functions

**`isfuture(obj)`**

   Return `True` if *obj* is either of:

   * an instance of `asyncio.Future`,
   * an instance of `asyncio.Task`,
   * a Future-like object with a `_asyncio_future_blocking`
     attribute.

   New in version 3.5

**`ensure_future(obj, *, loop=None)`**

   Return:

   * *obj* argument as is, if *obj* is a `Future`,
     a `Task`, or a Future-like object (`isfuture`
     is used for the test.)

   * a `Task` object wrapping *obj*, if *obj* is a
     coroutine (`iscoroutine` is used for the test);
     in this case the coroutine will be scheduled by
     `ensure_future()`.

   * a `Task` object that would await on *obj*, if *obj* is an
     awaitable (`inspect.isawaitable` is used for the test.)

   If *obj* is neither of the above a `TypeError` is raised.

   **Important:**

      Save a reference to the result of this function, to avoid
      a task disappearing mid-execution.

      See also the `create_task` function which is the
      preferred way for creating new tasks or use `asyncio.TaskGroup`
      which keeps reference to the task internally.

   Changed in version 3.5.1
      The function accepts any `awaitable` object.

   Changed in version 3.14
      Raises `RuntimeError` if *obj* is not a Future-like object
      and *loop* is not specified and there is no current event loop.

**`wrap_future(future, *, loop=None)`**

   Wrap a `concurrent.futures.Future` object in a
   `asyncio.Future` object.

   Changed in version 3.14
      Raises `RuntimeError` if *future* is not a Future-like object
      and *loop* is not specified and there is no current event loop.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-future.html. Licence: PSF License 2, examples 0BSD.
