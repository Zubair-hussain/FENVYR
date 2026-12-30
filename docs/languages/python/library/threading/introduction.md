# threading --- Thread-based parallelism: Introduction

The `threading` module provides a way to run multiple [threads](https://en.wikipedia.org/wiki/Thread_(computing)) (smaller
units of a process) concurrently within a single process. It allows for the
creation and management of threads, making it possible to execute tasks in
parallel, sharing memory space. Threads are particularly useful when tasks are
`I/O-bound`, such as file operations or making network requests,
where much of the time is spent waiting for external resources.

A typical use case for `threading` includes managing a pool of worker
threads that can process multiple tasks concurrently.  Here's a basic example of
creating and starting threads using `threading.Thread`:

```python
import threading
import time

def crawl(link, delay=3):
    print(f"crawl started for {link}")
    time.sleep(delay)  # Blocking I/O (simulating a network request)
    print(f"crawl ended for {link}")

links = [
    "https://python.org",
    "https://docs.python.org",
    "https://peps.python.org",
]

# Create a thread for each link
threads = []
for link in links:
    # Using `args` to pass positional arguments and `kwargs` for keyword arguments
    t = threading.Thread(target=crawl, args=(link,), kwargs={"delay": 2})
    threads.append(t)

# Start each thread
for t in threads:
    t.start()

# Wait for all threads to finish
for t in threads:
    t.join()
```

Changed in version 3.7
   This module used to be optional, it is now always available.

**See also:**

   `concurrent.futures.ThreadPoolExecutor` offers a higher level interface
   to push tasks to a background thread without blocking execution of the
   calling thread, while still being able to retrieve their results when needed.

   `queue` provides a thread-safe interface for exchanging data between
   running threads.

   `asyncio` offers an alternative approach to achieving task level
   concurrency without requiring the use of multiple operating system threads.

**Note:**

   In the Python 2.x series, this module contained `camelCase` names
   for some methods and functions. These are deprecated as of Python 3.10,
   but they are still supported for compatibility with Python 2.5 and lower.

**CPython detail:**

   In CPython, due to the `Global Interpreter Lock`, only one thread
   can execute Python code at once (even though certain performance-oriented
   libraries might overcome this limitation).
   If you want your application to make better use of the computational
   resources of multi-core machines, you are advised to use
   `multiprocessing` or `concurrent.futures.ProcessPoolExecutor`.
   However, threading is still an appropriate model if you want to run
   multiple I/O-bound tasks simultaneously.

---
Source: Python documentation, https://docs.python.org/3/library/threading.html. Licence: PSF License 2, examples 0BSD.
