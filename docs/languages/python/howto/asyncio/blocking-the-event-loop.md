# How asyncio works: Blocking the event loop

Since the event loop is a cooperative scheduler, a task which does not
suspend blocks the event loop. While it is running, no other tasks are
executed, no timers are fired and no I/O is processed.

In the following program a heartbeat should be printed every second, but
it is delayed by a blocking call to `time.sleep`:

```python
import asyncio
import time

async def heartbeat():
    while True:
        print(f"{time.strftime('%X')} heartbeat")
        await asyncio.sleep(1)

async def main():
    task = asyncio.create_task(heartbeat())
    await asyncio.sleep(2.5)
    print("starting slow work")
    time.sleep(3)  # Blocks the thread and hence the event loop.
    print("finished slow work")
    await asyncio.sleep(2)
    task.cancel()

asyncio.run(main())
```

```none
19:17:47 heartbeat
19:17:48 heartbeat
19:17:49 heartbeat
starting slow work
finished slow work
19:17:52 heartbeat
19:17:53 heartbeat
```

No heartbeat was printed for three seconds. The same happens with any
call which takes long to return, such as blocking network or file I/O, a
blocking database driver or a CPU-bound computation.

If an asynchronous version of the operation is available, it should be
used instead. Otherwise the blocking call can be offloaded to a separate
thread using `asyncio.to_thread`, which returns an awaitable so
the calling task is suspended while the call is running. Replacing the
`time.sleep(3)` line with

```python
await asyncio.to_thread(time.sleep, 3)
```

keeps the heartbeat running:

```none
19:17:54 heartbeat
19:17:55 heartbeat
19:17:56 heartbeat
starting slow work
19:17:57 heartbeat
19:17:58 heartbeat
19:17:59 heartbeat
finished slow work
19:18:00 heartbeat
19:18:01 heartbeat
```

The `debug mode` of asyncio can be used to
find such blocking calls. When it is enabled, for example using
`asyncio.run(main(), debug=True)`, callbacks and task steps which take
longer than 100 milliseconds are logged.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
