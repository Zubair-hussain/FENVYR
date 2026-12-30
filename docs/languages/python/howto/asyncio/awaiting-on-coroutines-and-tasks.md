# How asyncio works: Awaiting on coroutines and tasks

Awaiting on a coroutine and awaiting on a task behave differently, as the
following example shows:

```python
import asyncio

async def child(name):
    print(f"{name}: running")

async def main():
    task = asyncio.create_task(child("task"))
    print("main: created the task")
    await child("coroutine")
    print("main: awaited the coroutine")
    await task
    print("main: awaited the task")

asyncio.run(main())
```

```none
main: created the task
coroutine: running
main: awaited the coroutine
task: running
main: awaited the task
```

The task is created first but it runs after the coroutine.
`asyncio.create_task` only schedules the task, and it cannot start
executing until `main()` suspends. `await child("coroutine")` runs
the coroutine immediately as part of the current task. Since nothing in
it suspends, the event loop does not get to run and the scheduled task
keeps waiting. `await task` awaits on a future which is not done yet,
so `main()` is suspended and the event loop executes the task. When
the task completes, `main()` is scheduled to be resumed.

This means that a task is not necessarily suspended at every `await`.
Awaiting on a coroutine which does not suspend, or on a future which is
already done, continues without returning to the event loop, and the
other tasks do not get to run in the meantime. If a long-running loop
needs to let other tasks run, it can use `await asyncio.sleep(0)`,
which suspends the current task and resumes it in the next iteration of
the event loop.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
