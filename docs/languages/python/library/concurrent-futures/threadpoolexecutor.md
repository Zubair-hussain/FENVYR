# concurrent.futures --- Launching parallel tasks: ThreadPoolExecutor

`ThreadPoolExecutor` is an `Executor` subclass that uses a pool of
threads to execute calls asynchronously.

Deadlocks can occur when the callable associated with a `Future` waits on
the results of another `Future`.  For example:

```python
import time
def wait_on_b():
    time.sleep(5)
    print(b.result())  # b will never complete because it is waiting on a.
    return 5

def wait_on_a():
    time.sleep(5)
    print(a.result())  # a will never complete because it is waiting on b.
    return 6

executor = ThreadPoolExecutor(max_workers=2)
a = executor.submit(wait_on_b)
b = executor.submit(wait_on_a)
```

And:

```python
def wait_on_future():
    f = executor.submit(pow, 5, 2)
    # This will never complete because there is only one worker thread and
    # it is executing this function.
    print(f.result())

executor = ThreadPoolExecutor(max_workers=1)
future = executor.submit(wait_on_future)
# Note: calling future.result() would also cause a deadlock because
# the single worker thread is already waiting for wait_on_future().
```

**`ThreadPoolExecutor(max_workers=None, thread_name_prefix='', \`**

                              initializer=None, initargs=(), **ctxkwargs)

   An `Executor` subclass that uses a pool of at most *max_workers*
   threads to execute calls asynchronously.

   All threads enqueued to `ThreadPoolExecutor` will be joined before the
   interpreter can exit. Note that the exit handler which does this is
   executed *before* any exit handlers added using `atexit`. This means
   exceptions in the main thread must be caught and handled in order to
   signal threads to exit gracefully. For this reason, it is recommended
   that `ThreadPoolExecutor` not be used for long-running tasks.

   *initializer* is an optional callable that is called at the start of
   each worker thread; *initargs* is a tuple of arguments passed to the
   initializer.  Should *initializer* raise an exception, all currently
   pending jobs will raise a `concurrent.futures.thread.BrokenThreadPool`,
   as well as any attempt to submit more jobs to the pool.

   *ctxkwargs* is a mapping of additional keyword arguments passed to
   `prepare_context`, allowing customization of the worker execution
   context.

   **`prepare_context(initializer, initargs)`**

      Setting up the necessary context for creating worker instances in a
      pool-based executor (for example, in a concurrent environment like
      threads or interpreters).

      New in version 3.14

   Changed in version 3.5
      If *max_workers* is `None` or
      not given, it will default to the number of processors on the machine,
      multiplied by `5`, assuming that `ThreadPoolExecutor` is often
      used to overlap I/O instead of CPU work and the number of workers
      should be higher than the number of workers
      for `ProcessPoolExecutor`.

   Changed in version 3.6
      Added the *thread_name_prefix* parameter to allow users to
      control the `threading.Thread` names for worker threads created by
      the pool for easier debugging.

   Changed in version 3.7
      Added the *initializer* and *initargs* arguments.

   Changed in version 3.8
      Default value of *max_workers* is changed to `min(32, os.cpu_count() + 4)`.
      This default value preserves at least 5 workers for `I/O-bound` tasks.
      It utilizes at most 32 CPU cores for `CPU-bound` tasks which release the GIL.
      And it avoids using very large resources implicitly on many-core machines.

      ThreadPoolExecutor now reuses idle worker threads before starting
      *max_workers* worker threads too.

   Changed in version 3.13
      Default value of *max_workers* is changed to
      `min(32, (os.process_cpu_count() or 1) + 4)`.

   Changed in version 3.14
      Added *ctxkwargs* to pass additional arguments to `prepare_context`
      class method.

### ThreadPoolExecutor Example

```python
import concurrent.futures
import urllib.request

URLS = ['http://www.foxnews.com/',
        'http://www.cnn.com/',
        'http://europe.wsj.com/',
        'http://www.bbc.co.uk/',
        'http://nonexistent-subdomain.python.org/']

# Retrieve a single page and report the URL and contents
def load_url(url, timeout):
    with urllib.request.urlopen(url, timeout=timeout) as conn:
        return conn.read()

# We can use a with statement to ensure threads are cleaned up promptly
with concurrent.futures.ThreadPoolExecutor(max_workers=5) as executor:
    # Start the load operations and mark each future with its URL
    future_to_url = {executor.submit(load_url, url, 60): url for url in URLS}
    for future in concurrent.futures.as_completed(future_to_url):
        url = future_to_url[future]
        try:
            data = future.result()
        except Exception as exc:
            print('%r generated an exception: %s' % (url, exc))
        else:
            print('%r page is %d bytes' % (url, len(data)))
```

---
Source: Python documentation, https://docs.python.org/3/library/concurrent.futures.html. Licence: PSF License 2, examples 0BSD.
