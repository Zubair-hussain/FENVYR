# How asyncio works: Event loops and threads

Since each thread can only run one event loop at a time, asyncio
internally does book-keeping for each thread running an event loop and
primarily stores three key pieces of state:

1. **Current loop**: When a thread starts running an event loop, it sets
   its current loop to the instance of the running event loop. Once the
   event loop is stopped, the current loop is reset. The current loop is
   used to associate futures, tasks and callbacks with the running event
   loop. The current loop can be accessed using
   `asyncio.get_running_loop`.

2. **Tasks**: When a task is created, it is added to the set of tasks of
   the current event loop, and once the task is completed, it is removed
   from the set. This allows each loop to manage its own tasks
   independently. The set of tasks can be accessed using
   `asyncio.all_tasks`.

3. **Current task**: When a task starts executing, it is set as the
   current task for the event loop, and once the task completes or
   suspends by awaiting on something, the current task is reset.
   High-level APIs such as `asyncio.timeout` and
   `asyncio.TaskGroup` rely on the current task for proper
   cancellation of tasks. The current task can be accessed using
   `asyncio.current_task`.

Multiple threads can each run their own event loop, and each thread only
sees its own state:

```python
import asyncio
import threading

async def main():
    name = threading.current_thread().name
    tasks = asyncio.all_tasks()
    await asyncio.sleep(1)
    print(f"{name}: {len(tasks)} task in this event loop")

threads = [
    threading.Thread(target=asyncio.run, args=(main(),))
    for _ in range(3)
]
for thread in threads:
    thread.start()
for thread in threads:
    thread.join()
```

```none
Thread-1 (run): 1 task in this event loop
Thread-3 (run): 1 task in this event loop
Thread-2 (run): 1 task in this event loop
```

An event loop and its futures and tasks are not thread-safe and should
only be used from the thread running the event loop. To schedule
a callback or a coroutine on an event loop running in a different thread,
`loop.call_soon_threadsafe` and
`asyncio.run_coroutine_threadsafe` should be used, which also wake
up the event loop if it is blocked waiting for I/O.

Since all the tasks of an event loop run in a single thread, CPU-bound
tasks, which would otherwise block the event loop, are typically
offloaded to separate threads. However, the `global interpreter
lock` limits true parallel execution of Python code across threads.
Hence, even when tasks are offloaded, they still compete for the GIL for
execution. The GIL also prevents execution of multiple event loops in
parallel running in different threads.

The `free-threaded build` of CPython removes the GIL, allowing
multiple threads to execute in parallel. This means that the offloaded
tasks run in parallel with the event loop, and multiple event loops can
run in parallel in different threads, which enables asyncio applications
to scale across multiple CPU cores. See `asyncio-threading` for
more details.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
