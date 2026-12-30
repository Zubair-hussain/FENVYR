# How asyncio works: Futures

A `Future` represents a result which will be available later. A
future starts in the *pending* state and maintains a list of callbacks.
When `Future.set_result` or `Future.set_exception` is
called, the future becomes *done* and its callbacks are scheduled on the
event loop.

```python
import asyncio

async def main():
    loop = asyncio.get_running_loop()
    future = loop.create_future()
    future.add_done_callback(lambda f: print(f"callback: {f.result()}"))
    loop.call_later(1, future.set_result, "done!")

    print("waiting for the future")
    result = await future
    print(f"main: {result}")

asyncio.run(main())
```

```none
waiting for the future
callback: done!
main: done!
```

A future does not perform any work itself, it only stores the result of
work which is done somewhere else. In this example the result is set by
a timer. A callback can set the result of a future and a coroutine can
await on the future to get that result.

When a pending future is awaited, its `__await__` method yields the
future itself, in the same way as `Suspend` yielded `"paused"` in the
previous section. When the coroutine is resumed, it returns the result of
the future or raises its exception. Whatever is running the coroutine
gets the future and knows that the coroutine cannot continue until that
future is done.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
