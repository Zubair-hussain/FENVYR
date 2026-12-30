# Coroutines and tasks: Task cancellation

A task is cancelled by calling `Task.cancel`. The call does not
stop the task, it only requests the cancellation. The task receives the
request as an `asyncio.CancelledError` exception raised inside its
coroutine, which gives the coroutine a chance to clean up before the
task ends.

In the following program a task is cancelled while it is sleeping:

```python
import asyncio

async def worker():
    try:
        print("worker: waiting")
        await asyncio.sleep(3600)
    finally:
        print("worker: cleaning up")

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
worker: cleaning up
main: worker was cancelled
```

When `main()` called `task.cancel()`, the task was suspended at
`await asyncio.sleep(3600)`. In the next iteration of the event loop,
`asyncio.CancelledError` was raised at that `await` and
propagated through `worker()` like any other exception, running the
`finally` block on its way. Since the exception propagated out of the
coroutine, the task became *cancelled*: `Task.cancelled` returns
`True` for it and awaiting on it raises `asyncio.CancelledError`,
which is what `main()` caught.

Since a task can only be interrupted where it is suspended, the point at
which the exception is raised depends on what the task is doing:

1. **Suspended**: The exception is raised at the `await` where the
   task is suspended. If the task is awaiting on another task or future,
   that one is cancelled as well, so the request propagates down the
   whole chain of awaited objects.

2. **Running**: A task which cancels itself keeps running, and the
   exception is raised at the next `await` where it would suspend.

3. **Not started**: The coroutine of the task never starts executing.

### Cleaning up on cancellation

A coroutine should use `try` ... `finally` blocks and
context managers to release its resources, which then works for
cancellation in the same way as for any other exception.
`asyncio.CancelledError` directly subclasses `BaseException`,
so an `except Exception` clause does not catch it and most code does
not need to be aware of it. If it is caught explicitly, or by a bare
`except` or an `except BaseException` clause, it should be re-raised
once the clean-up is complete.

The clean-up code can itself `await`. It is not interrupted by the
request which is already being handled, however it is interrupted if the
task is cancelled again in the meantime. `asyncio.shield` can be
used for clean-up which must run to completion.

### Sources of cancellation

It is important to understand that tasks are not only cancelled by
explicit calls to `Task.cancel`. asyncio itself cancels tasks in
the following cases:

1. **Timeouts**: `asyncio.timeout`, `asyncio.timeout_at` and
   `asyncio.wait_for` cancel the code they are waiting on when the
   deadline passes, and convert the resulting
   `asyncio.CancelledError` into `TimeoutError`.

2. **Task groups**: A `asyncio.TaskGroup` cancels its remaining
   tasks and the body of its `async with` block when one of the tasks
   fails or when `TaskGroup.cancel` is called.

3. **Awaiting**: When a task is cancelled while it is waiting on other
   tasks using `await task`, `asyncio.gather` or
   `asyncio.wait_for`, those tasks are cancelled too.
   `asyncio.shield` and `asyncio.wait` do not pass the
   cancellation on.

4. **Runner**: `asyncio.run` and `asyncio.Runner` cancel
   the main task when `Ctrl-C` is pressed (see
   `asyncio-handling-keyboard-interruption`), and they cancel all
   the tasks which are still running when the main coroutine completes.

Hence any `await` can raise `asyncio.CancelledError`, even in a
program which never calls `Task.cancel`.

### Suppressing cancellation

A coroutine which catches `asyncio.CancelledError` and does not
re-raise it continues to run, so `Task.cancel` does not guarantee
that the task will be cancelled. The asyncio components that enable
structured concurrency, like `asyncio.TaskGroup` and
`asyncio.timeout`, are implemented using cancellation internally
and misbehave if a coroutine swallows the exception.

In the following program the timeout should stop `poll()` after 2
seconds:

```python
import asyncio

async def poll():
    while True:
        try:
            await asyncio.sleep(1)
        except asyncio.CancelledError:
            print("poll: ignoring cancellation")

async def main():
    async with asyncio.timeout(2):
        await poll()

asyncio.run(main())
```

```none
poll: ignoring cancellation
```

The message is printed after 2 seconds, but the program never exits.
`asyncio.timeout` cancels the task only once when the deadline
passes, and since `poll()` swallowed that request, nothing interrupts
the loop anymore.

In the rare cases where suppressing `asyncio.CancelledError` is
truly desired, `Task.uncancel` should also be called to completely
remove the cancellation state of the task. Other than that, user code
should not generally call `Task.uncancel`.

### Waiting for a cancelled task

After cancelling a task, it is often necessary to wait until it has
finished cleaning up. Awaiting on the task raises
`asyncio.CancelledError`, which has to be caught. However, the same
exception is raised if the waiting task is itself cancelled in the
meantime, and that request should not be suppressed.
`Task.cancelling` can be used to tell the two cases apart:

```python
async def stop(task):
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        if asyncio.current_task().cancelling() > 0:
            # The current task is being cancelled as well.
            raise
```

Tasks created in a `asyncio.TaskGroup` do not need this, since
the task group waits for its tasks on its own.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-task.html. Licence: PSF License 2, examples 0BSD.
