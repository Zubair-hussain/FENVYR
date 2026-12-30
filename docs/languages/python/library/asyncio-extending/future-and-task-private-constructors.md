# Extending: Future and Task private constructors

A `asyncio.Future` or `asyncio.Task` should never be
created directly, and `loop.create_future`,
`loop.create_task` or `asyncio.create_task` should be used
instead.

However, a third-party event loop can reuse the built-in future and task
implementations, which are complex and highly optimized. For this
purpose the following *private* constructors are documented. They are
internal APIs and their signatures can change in a new Python version:

**`Future.__init__(*, loop=None)`**

   Create a built-in future instance.

   *loop* is an optional event loop instance.

**`Task.__init__(coro, *, loop=None, name=None, context=None, eager_start=False)`**

   Create a built-in task instance.

   *loop* is an optional event loop instance. The rest of arguments are described in
   `loop.create_task` description.

   Changed in version 3.11

      *context* argument is added.

   Changed in version 3.12

      *eager_start* argument is added.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-extending.html. Licence: PSF License 2, examples 0BSD.
