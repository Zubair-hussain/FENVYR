# concurrent.futures --- Launching parallel tasks: Executor Objects

**`Executor`**

   An abstract class that provides methods to execute calls asynchronously.  It
   should not be used directly, but through its concrete subclasses.

   **`submit(fn, /, *args, **kwargs)`**

      Schedules the callable, *fn*, to be executed as `fn(*args, **kwargs)`
      and returns a `Future` object representing the execution of the
      callable.

```python
with ThreadPoolExecutor(max_workers=1) as executor:
    future = executor.submit(pow, 323, 1235)
    print(future.result())
```

   **`map(fn, *iterables, timeout=None, chunksize=1, buffersize=None)`**

      Similar to `map(fn, *iterables)` except:

      * The *iterables* are collected immediately rather than lazily, unless a
        *buffersize* is specified to limit the number of submitted tasks whose
        results have not yet been yielded. If the buffer is full, iteration over
        the *iterables* pauses until a result is yielded from the buffer.

      * *fn* is executed asynchronously and several calls to
        *fn* may be made concurrently.

      The returned iterator raises a `TimeoutError`
      if `iterator.__next__` is called and the result isn't available
      after *timeout* seconds from the original call to `Executor.map`.
      *timeout* can be an int or a float.
      It cancels all future calls of *fn* and closes the iterator.
      If *timeout* is not specified or
      `None`, there is no limit to the wait time.

      If a *fn* call raises an exception, then that exception will be
      raised when its value is retrieved from the iterator.
      It does not cancel future calls of *fn*.

      The returned iterator has method `close` which cancels all
      future calls of *fn* and discards the results of already finished calls
      if they are available.

      When using `ProcessPoolExecutor`, this method chops *iterables*
      into a number of chunks which it submits to the pool as separate
      tasks.  The (approximate) size of these chunks can be specified by
      setting *chunksize* to a positive integer.  For very long iterables,
      using a large value for *chunksize* can significantly improve
      performance compared to the default size of 1.  With
      `ThreadPoolExecutor` and `InterpreterPoolExecutor`,
      *chunksize* has no effect.

      Changed in version 3.5
         Added the *chunksize* parameter.

      Changed in version 3.14
         Added the *buffersize* parameter.

      Changed in version 3.16
         The returned iterator is no longer automatically closed if a *fn*
         call raises an exception.

   **`shutdown(wait=True, *, cancel_futures=False)`**

      Signal the executor that it should free any resources that it is using
      when the currently pending futures are done executing.  Calls to
      `Executor.submit` and `Executor.map` made after shutdown will
      raise `RuntimeError`.

      If *wait* is `True` then this method will not return until all the
      pending futures are done executing and the resources associated with the
      executor have been freed.  If *wait* is `False` then this method will
      return immediately and the resources associated with the executor will be
      freed when all pending futures are done executing.  Regardless of the
      value of *wait*, the entire Python program will not exit until all
      pending futures are done executing.

      If *cancel_futures* is `True`, this method will cancel all pending
      futures that the executor has not started running. Any futures that
      are completed or running won't be cancelled, regardless of the value
      of *cancel_futures*.

      If both *cancel_futures* and *wait* are `True`, all futures that the
      executor has started running will be completed prior to this method
      returning. The remaining futures are cancelled.

      You can avoid having to call this method explicitly if you use the executor
      as a `context manager` via the  `with` statement, which
      will shutdown the `Executor` (waiting as if `Executor.shutdown`
      were called with *wait* set to `True`):

```python
import shutil
with ThreadPoolExecutor(max_workers=4) as e:
    e.submit(shutil.copy, 'src1.txt', 'dest1.txt')
    e.submit(shutil.copy, 'src2.txt', 'dest2.txt')
    e.submit(shutil.copy, 'src3.txt', 'dest3.txt')
    e.submit(shutil.copy, 'src4.txt', 'dest4.txt')
```

      Changed in version 3.9
         Added the *cancel_futures* parameter.

---
Source: Python documentation, https://docs.python.org/3/library/concurrent.futures.html. Licence: PSF License 2, examples 0BSD.
