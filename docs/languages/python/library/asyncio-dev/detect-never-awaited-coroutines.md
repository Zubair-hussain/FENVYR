# Developing with asyncio: Detect never-awaited coroutines

When a coroutine function is called, but not awaited
(e.g. `coro()` instead of `await coro()`)
or the coroutine is not scheduled with `asyncio.create_task`, asyncio
will emit a `RuntimeWarning`:

```python
import asyncio

async def test():
    print("never scheduled")

async def main():
    test()

asyncio.run(main())
```

Output:

```python
test.py:7: RuntimeWarning: coroutine 'test' was never awaited
  test()
```

Output in debug mode:

```python
test.py:7: RuntimeWarning: coroutine 'test' was never awaited
Coroutine created at (most recent call last)
  File "test.py", line 9, in <module>
    asyncio.run(main(), debug=True)

  < .. >

  File "test.py", line 7, in main
    test()
  test()
```

The usual fix is to either await the coroutine or call the
`asyncio.create_task` function:

```python
async def main():
    await test()
```

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-dev.html. Licence: PSF License 2, examples 0BSD.
