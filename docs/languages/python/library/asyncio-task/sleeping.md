# Coroutines and tasks: Sleeping

**`sleep(delay, result=None)`**

   Block for *delay* seconds.

   If *result* is provided, it is returned to the caller
   when the coroutine completes.

   `sleep()` always suspends the current task, allowing other tasks
   to run.

   Setting the delay to 0 provides an optimized path to allow other
   tasks to run. This can be used by long-running functions to avoid
   blocking the event loop for the full duration of the function call.

   Example of coroutine displaying the current date every second
   for 5 seconds:

```python
import asyncio
import datetime as dt

async def display_date():
    loop = asyncio.get_running_loop()
    end_time = loop.time() + 5.0
    while True:
        print(dt.datetime.now())
        if (loop.time() + 1.0) >= end_time:
            break
        await asyncio.sleep(1)

asyncio.run(display_date())
```

   Changed in version 3.10
      Removed the *loop* parameter.

   Changed in version 3.13
      Raises `ValueError` if *delay* is `math.nan`.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-task.html. Licence: PSF License 2, examples 0BSD.
