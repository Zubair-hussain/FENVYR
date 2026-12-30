# How asyncio works: Cancellation

A suspended task is not running, so it cannot be interrupted directly.
When `Task.cancel` is called, the task is scheduled to run one
more step, and in that step `asyncio.CancelledError` is raised
inside the coroutine at the `await` where it was suspended. This is
done using `coroutine.throw` instead of `coroutine.send`.

```python
import asyncio

async def worker():
    try:
        print("worker: waiting")
        await asyncio.sleep(3600)
    except asyncio.CancelledError:
        print("worker: cancelled, cleaning up")
        raise

async def main():
    task = asyncio.create_task(worker())
    await asyncio.sleep(1)
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        print("main: worker was cancelled")

asyncio.run(main())
```

```none
worker: waiting
worker: cancelled, cleaning up
main: worker was cancelled
```

The exception propagates through the awaiting coroutines like any other
exception, so `try` ... `finally` blocks and context
managers are able to clean up.

Since the exception is raised at an `await`, a task can only be
cancelled where it is suspended, and the code between two suspensions is
never interrupted by cancellation. After cleaning up, a coroutine should
re-raise `asyncio.CancelledError` instead of suppressing it.
High-level APIs such as `asyncio.timeout` and
`asyncio.TaskGroup` rely on it for proper cancellation of tasks.
See `asyncio-cancellation` for how to handle cancellation in
applications.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
