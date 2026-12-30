# Extending: Future-compatible objects

A third-party future implementation which does not inherit from
`asyncio.Future` should define the following private attribute, so
that it is accepted by `asyncio.isfuture` and can be awaited on by tasks:

**`Future._asyncio_future_blocking`**

   The presence of this attribute, with a value other than `None`, marks
   a class as compatible with `asyncio.Future`.

   The `__await__()` method of the future should set it to `True` before
   yielding the future, and the task which receives the future resets it to
   `False`. This allows the task to tell a correct `await future` apart
   from an incorrect `yield future`.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-extending.html. Licence: PSF License 2, examples 0BSD.
