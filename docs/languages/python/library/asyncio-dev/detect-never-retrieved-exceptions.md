# Developing with asyncio: Detect never-retrieved exceptions

If a `Future.set_exception` is called but the Future object is
never awaited on, the exception would never be propagated to the
user code.  In this case, asyncio would emit a log message when the
Future object is garbage collected.

Example of an unhandled exception:

```python
import asyncio

async def bug():
    raise Exception("not consumed")

async def main():
    asyncio.create_task(bug())

asyncio.run(main())
```

Output:

```python
Task exception was never retrieved
future: <Task finished name='Task-2' coro=<bug() done, defined at test.py:3>
  exception=Exception('not consumed')>
Traceback (most recent call last):
  File "test.py", line 4, in bug
    raise Exception("not consumed")
Exception: not consumed
```

`Enable the debug mode` to get the
traceback where the task was created:

```python
asyncio.run(main(), debug=True)
```

Output in debug mode:

```python
Task exception was never retrieved
future: <Task finished name='Task-2' coro=<bug() done, defined at test.py:3>
  exception=Exception('not consumed') created at asyncio/tasks.py:409>
source_traceback: Object created at (most recent call last):
  File "test.py", line 9, in <module>
    asyncio.run(main(), debug=True)

< .. >

  File "test.py", line 7, in main
    asyncio.create_task(bug())
  File "asyncio/tasks.py", line 409, in create_task
    return loop.create_task(coro, **kwargs)
Traceback (most recent call last):
  File "test.py", line 4, in bug
    raise Exception("not consumed")
Exception: not consumed
```

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-dev.html. Licence: PSF License 2, examples 0BSD.
