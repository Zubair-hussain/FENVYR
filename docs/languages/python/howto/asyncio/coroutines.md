# How asyncio works: Coroutines

Calling a function defined using `async def` does not execute
its body. It returns a `coroutine` object which holds the state of
the function, and the body is not executed until the coroutine is
started.

Coroutines are usually run by asyncio, but they can also be run manually
without an event loop. The `coroutine.send` method of a coroutine
runs it until it suspends:

```python
class Suspend:
    def __await__(self):
        reply = yield "paused"
        return reply

async def inner():
    print("inner: suspending")
    reply = await Suspend()
    print(f"inner: resumed with {reply}")
    return reply * 2

async def outer():
    value = await inner()
    return value + 1
```

```python
>>> coro = outer()
>>> coro
<coroutine object outer at 0x1032e1310>
>>> coro.send(None)
inner: suspending
'paused'
>>> coro.send(20)
inner: resumed with 20
Traceback (most recent call last):
  ...
StopIteration: 41
```

`await` can be used with any object which has an
`object.__await__` method returning an iterator. In this example,
`Suspend.__await__` is a generator and its `yield` is what suspends
the coroutine. A coroutine cannot use `yield` directly to suspend
itself as that would make it an `asynchronous generator`, hence
awaiting on such an object is the only way for a coroutine to suspend.

When the `yield` in `Suspend.__await__` is executed, both `inner()`
and `outer()` are suspended and the yielded value `"paused"` is
returned by `coro.send(None)`. When the coroutine is resumed by calling
`coro.send(20)`, the value is passed back to the `yield` and both
coroutines continue from where they were suspended. Once the coroutine
completes, `StopIteration` is raised with the return value of the
coroutine.

Note that `await inner()` did not suspend `outer()` by itself.
Awaiting on a coroutine runs it immediately as part of the caller,
similar to a regular function call. The coroutines are suspended only
when the innermost awaited object yields.

In asyncio, coroutines are run by *tasks* and the values they yield are
*futures*.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
