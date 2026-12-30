# Data model: Coroutines

### Awaitable Objects

An `awaitable` object generally implements an `object.__await__` method.
`Coroutine objects` returned from `async def` functions
are awaitable.

**Note:**

   The `generator iterator` objects returned from generators
   decorated with `types.coroutine`
   are also awaitable, but they do not implement `object.__await__`.

**`object.__await__(self)`**

   Must return an `iterator`.  Should be used to implement
   `awaitable` objects.  For instance, `asyncio.Future` implements
   this method to be compatible with the `await` expression.
   The `object` class itself is not awaitable and does not provide
   this method.

   **Note:**

      The language doesn't place any restriction on the type or value of the
      objects yielded by the iterator returned by `__await__`, as this is
      specific to the implementation of the asynchronous execution framework
      (e.g. `asyncio`) that will be managing the `awaitable` object.

New in version 3.5

**See also:** `492` for additional information about awaitable objects.

### Coroutine Objects

`Coroutine objects` are `awaitable` objects.
A coroutine's execution can be controlled by calling `object.__await__` and
iterating over the result.  When the coroutine has finished executing and
returns, the iterator raises `StopIteration`, and the exception's
`StopIteration.value` attribute holds the return value.  If the
coroutine raises an exception, it is propagated by the iterator.  Coroutines
should not directly raise unhandled `StopIteration` exceptions.

Coroutines also have the methods listed below, which are analogous to
those of generators (see `generator-methods`).  However, unlike
generators, coroutines do not directly support iteration.

Coroutines are `generic` over the types of their yield, send,
and return values, respectively.

Changed in version 3.5.2
   It is a `RuntimeError` to await on a coroutine more than once.

**`coroutine.send(value)`**

   Starts or resumes execution of the coroutine.  If *value* is `None`,
   this is equivalent to advancing the iterator returned by
   `object.__await__`.  If *value* is not `None`, this method delegates
   to the `generator.send` method of the iterator that caused
   the coroutine to suspend.  The result (return value,
   `StopIteration`, or other exception) is the same as when
   iterating over the `__await__` return value, described above.

**`coroutine.throw(value)`**

            coroutine.throw(type[, value[, traceback]])

   Raises the specified exception in the coroutine.  This method delegates
   to the `generator.throw` method of the iterator that caused
   the coroutine to suspend, if it has such a method.  Otherwise,
   the exception is raised at the suspension point.  The result
   (return value, `StopIteration`, or other exception) is the same as
   when iterating over the `object.__await__` return value, described
   above.  If the exception is not caught in the coroutine, it propagates
   back to the caller.

   Changed in version 3.12

      The second signature \(type\[, value\[, traceback\]\]\) is deprecated and
      may be removed in a future version of Python.

**`coroutine.close()`**

   Causes the coroutine to clean itself up and exit.  If the coroutine
   is suspended, this method first delegates to the `generator.close`
   method of the iterator that caused the coroutine to suspend, if it
   has such a method.  Then it raises `GeneratorExit` at the
   suspension point, causing the coroutine to immediately clean itself up.
   Finally, the coroutine is marked as having finished executing, even if
   it was never started.

   Coroutine objects are automatically closed using the above process when
   they are about to be destroyed.

### Asynchronous Iterators

An *asynchronous iterator* can call asynchronous code in
its `__anext__` method.

Asynchronous iterators can be used in an `async for` statement.

The `object` class itself does not provide these methods.

**`object.__aiter__(self)`**

   Must return an *asynchronous iterator* object.

**`object.__anext__(self)`**

   Must return an *awaitable* resulting in a next value of the iterator.  Should
   raise a `StopAsyncIteration` error when the iteration is over.

An example of an asynchronous iterable object:

```python
class Reader:
    async def readline(self):
        ...

    def __aiter__(self):
        return self

    async def __anext__(self):
        val = await self.readline()
        if val == b'':
            raise StopAsyncIteration
        return val
```

New in version 3.5

Changed in version 3.7
   Prior to Python 3.7, `object.__aiter__` could return an *awaitable*
   that would resolve to an
   `asynchronous iterator`.

   Starting with Python 3.7, `object.__aiter__` must return an
   asynchronous iterator object.  Returning anything else
   will result in a `TypeError` error.

### Asynchronous Context Managers

An *asynchronous context manager* is a *context manager* that is able to
suspend execution in its `__aenter__` and `__aexit__` methods.

Asynchronous context managers can be used in an `async with` statement.

The `object` class itself does not provide these methods.

**`object.__aenter__(self)`**

   Semantically similar to `object.__enter__`, the only
   difference being that it must return an *awaitable*.

**`object.__aexit__(self, exc_type, exc_value, traceback)`**

   Semantically similar to `object.__exit__`, the only
   difference being that it must return an *awaitable*.

An example of an asynchronous context manager class:

```python
class AsyncContextManager:
    async def __aenter__(self):
        await log('entering context')

    async def __aexit__(self, exc_type, exc, tb):
        await log('exiting context')
```

New in version 3.5

---
Source: Python documentation, https://docs.python.org/3/reference/datamodel.html. Licence: PSF License 2, examples 0BSD.
