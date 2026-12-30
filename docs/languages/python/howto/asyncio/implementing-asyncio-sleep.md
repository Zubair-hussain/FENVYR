# How asyncio works: Implementing asyncio.sleep

All the operations which wait in asyncio work in the same way: create a
future, arrange for its result to be set later and await on it. For
sleeping, the result is set by a timer:

```python
import asyncio
import time

async def sleep(delay):
    loop = asyncio.get_running_loop()
    future = loop.create_future()
    handle = loop.call_later(delay, future.set_result, None)
    try:
        await future
    finally:
        handle.cancel()

async def ticker():
    while True:
        print("tick")
        await sleep(1)

async def main():
    task = asyncio.create_task(ticker())
    start = time.perf_counter()
    await sleep(3.5)
    print(f"slept for {time.perf_counter() - start:.1f} seconds")
    task.cancel()

asyncio.run(main())
```

```none
tick
tick
tick
tick
slept for 3.5 seconds
```

The ticker task keeps running while `main()` is sleeping, as `sleep`
only suspends the task which awaits on it. Between the ticks the program
does not use any CPU time, because the event loop itself is blocked
waiting for the next timer. The `finally` block cancels the timer if
the sleeping task is cancelled, which is what happens to the ticker task
at the end. `asyncio.sleep` is implemented in the same way.

Sleeping should not be implemented as a loop which checks the current
time and yields to the event loop until the delay has elapsed. Such a
loop is a busy wait. The task is ready to run in every iteration, so the
event loop never blocks and one CPU core is used at 100% for the whole
duration of the sleep.

Note that the timer is not guaranteed to fire exactly after the delay.
The callback is executed in the first iteration of the event loop after
the timer is due, so if another task is blocking the event loop at that
time, the sleep takes longer.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
