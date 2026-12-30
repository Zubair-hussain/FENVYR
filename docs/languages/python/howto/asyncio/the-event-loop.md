# How asyncio works: The event loop

asyncio uses an event loop as a scheduler to enable highly efficient
I/O-bound concurrency by switching between tasks during non-blocking I/O
operations. All the tasks of an event loop run in a single thread. When
the running task has to wait for something, such as a response from the
network, the event loop switches to another task which is ready to run.

The following program simulates downloading three pages. Each download
spends most of its time waiting, which is simulated here using
`asyncio.sleep`:

```python
import asyncio
import time

async def fetch(name, delay):
    """Simulate downloading a page which takes *delay* seconds."""
    print(f"{name}: request sent")
    await asyncio.sleep(delay)  # Stand-in for waiting on the network.
    print(f"{name}: response received")
    return f"<page {name}>"

async def main():
    start = time.perf_counter()
    pages = await asyncio.gather(
        fetch("a", 2),
        fetch("b", 1),
        fetch("c", 3),
    )
    print(pages)
    print(f"took {time.perf_counter() - start:.1f} seconds")

asyncio.run(main())
```

```none
a: request sent
b: request sent
c: request sent
b: response received
a: response received
c: response received
['<page a>', '<page b>', '<page c>']
took 3.0 seconds
```

The three downloads took 3 seconds in total, which is the time taken by
the slowest one, instead of the 6 seconds it would take to run them one
after another. When `fetch("a", 2)` reached its `await`, the event
loop switched to `fetch("b", 1)`, and when that reached its `await`,
to `fetch("c", 3)`. At this point all three requests were sent and all
three downloads were waiting at the same time. `fetch("b", 1)` has the
shortest delay so it received its response first, after 1 second,
followed by `fetch("a", 2)` after 2 seconds and `fetch("c", 3)`
after 3 seconds. Once all three were done, `asyncio.gather`
returned their results as a list, in the order in which they were passed
and not the order in which they finished.

It is important to understand that the event loop is a *cooperative*
scheduler. The operating system can interrupt a thread at any point to
run another one, however the event loop never interrupts a running task.
A task runs until it suspends by awaiting on something, and only then
the event loop gets to run the next task.

For scheduling, the event loop primarily stores three pieces of state:

1. **Ready queue**: The callbacks which are ready to be executed.

2. **Timers**: The callbacks which are scheduled to be executed at a
   later time, ordered by the time at which they are due.

3. **I/O**: The file descriptors, mostly sockets, which the event loop
   is monitoring, along with the callbacks to be executed when they
   become readable or writable.

When the event loop is running, it repeats the following steps:

1. Compute the timeout for waiting on I/O. If there are callbacks in the
   ready queue then the timeout is zero. Otherwise, the timeout is the
   time remaining until the earliest timer is due.

2. Wait for the monitored sockets to become ready, for at most the
   computed timeout. The event loop leverages platform-specific support
   for asynchronous I/O, such as `epoll` on Linux, `kqueue` on macOS,
   and `IOCP` on Windows, to perform this efficiently. This is the only
   place where the event loop blocks, so when there is nothing to do the
   thread sleeps here without using any CPU time.

3. Add the callbacks of the sockets which are ready and of the timers
   which are due to the ready queue.

4. Execute the callbacks in the ready queue one by one. Callbacks which
   get scheduled while this step is running are executed in the next
   iteration.

Callbacks can be scheduled directly using `loop.call_soon` and
`loop.call_later`:

```python
import asyncio

loop = asyncio.new_event_loop()
loop.call_later(0.2, print, "third (timer)")
loop.call_soon(print, "first")
loop.call_soon(print, "second")
loop.call_later(0.3, loop.stop)
loop.run_forever()
loop.close()
```

```none
first
second
third (timer)
```

Note that the event loop only executes callbacks, which are regular
functions, and it has no knowledge of coroutines.

In practice, the event loop is rarely created manually as in the
example above. Usually `asyncio.run` is used, which creates a new
event loop, runs the given coroutine until it completes and then closes
the event loop.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
