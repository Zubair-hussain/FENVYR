# How asyncio works: Tasks

A `Task` wraps a coroutine and runs it on the event loop. The
coroutine is run one step at a time, where a step runs the coroutine
until it suspends.

The following class is a minimal implementation of a task. It is only
meant to explain how tasks work and it does not support exceptions,
cancellation, context variables and many other things which
`asyncio.Task` does.

```python
import asyncio

class MiniTask:
    def __init__(self, coro, loop):
        self.coro = coro
        self.loop = loop
        self.finished = loop.create_future()
        loop.call_soon(self.step)

    def step(self, _=None):
        try:
            # Run the coroutine until it suspends.
            blocker = self.coro.send(None)
        except StopIteration as exc:
            # The coroutine has completed.
            self.finished.set_result(exc.value)
        else:
            if blocker is None:
                # A bare yield, run the next step in the next iteration.
                self.loop.call_soon(self.step)
            else:
                # Waiting on a future, run the next step when it is done.
                blocker.add_done_callback(self.step)

async def countdown(name, n):
    for i in range(n, 0, -1):
        print(f"{name}: {i}")
        await asyncio.sleep(0.5)
    return f"{name} finished"

loop = asyncio.new_event_loop()
x = MiniTask(countdown("x", 2), loop)
y = MiniTask(countdown("y", 3), loop)
print(loop.run_until_complete(y.finished))
print(x.finished.result())
loop.close()
```

```none
x: 2
y: 3
x: 1
y: 2
y: 1
y finished
x finished
```

Here is how `countdown("x", 2)` gets executed:

1. When the `MiniTask` is created, it schedules its `step` method on
   the event loop using `loop.call_soon`.

2. The event loop calls `step`, which calls `send(None)` on the
   coroutine. The coroutine prints `x: 2` and reaches
   `await asyncio.sleep(0.5)`. Internally, `asyncio.sleep`
   creates a future, schedules a timer to set its result and awaits on
   it. The future is yielded and is returned by `send`.

3. `step` adds itself as a callback to the future and returns to the
   event loop. The coroutine is now suspended. The task is not in the
   ready queue, so it is not executed again until the future is done.

4. The event loop executes the other callbacks, which in this case is a
   step of `y`, and then waits for the timer. When the timer is due it
   sets the result of the future, which schedules `step` again.

5. The event loop calls `step` and the coroutine continues after the
   `await`.

Switching between tasks is therefore just the `step` of one task
returning to the event loop and the event loop calling the next callback
in the ready queue. A task which is waiting does not use any CPU time, as
it is only a suspended coroutine and a callback registered on a future.

`asyncio.Task` works the same way. It is also a subclass of
`Future` which becomes done when its coroutine completes. This
allows a task to await on another task, and it is how
`asyncio.gather` and `asyncio.TaskGroup` wait for their
tasks. Tasks are created using `asyncio.create_task` or
`TaskGroup.create_task`.

**Note:**

   The event loop only keeps weak references to tasks, so a reference
   must be kept to every created task, or `asyncio.TaskGroup`
   should be used which does that automatically. See
   `asyncio.create_task` for details.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
