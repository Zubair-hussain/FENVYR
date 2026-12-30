# queue --- A synchronized queue class: Queue Objects

Queue objects (`Queue`, `LifoQueue`, or `PriorityQueue`)
provide the public methods described below.

**`Queue.qsize()`**

   Return the approximate size of the queue.  Note, qsize() > 0 doesn't
   guarantee that a subsequent get() will not block, nor will qsize() < maxsize
   guarantee that put() will not block.

**`Queue.empty()`**

   Return `True` if the queue is empty, `False` otherwise.  If empty()
   returns `True` it doesn't guarantee that a subsequent call to put()
   will not block.  Similarly, if empty() returns `False` it doesn't
   guarantee that a subsequent call to get() will not block.

**`Queue.full()`**

   Return `True` if the queue is full, `False` otherwise.  If full()
   returns `True` it doesn't guarantee that a subsequent call to get()
   will not block.  Similarly, if full() returns `False` it doesn't
   guarantee that a subsequent call to put() will not block.

**`Queue.put(item, block=True, timeout=None)`**

   Put *item* into the queue.  If optional args *block* is true and *timeout* is
   `None` (the default), block if necessary until a free slot is available.  If
   *timeout* is a positive number, it blocks at most *timeout* seconds and raises
   the `Full` exception if no free slot was available within that time.
   Otherwise (*block* is false), put an item on the queue if a free slot is
   immediately available, else raise the `Full` exception (*timeout* is
   ignored in that case).

   Raises `ShutDown` if the queue has been shut down.

**`Queue.put_nowait(item)`**

   Equivalent to `put(item, block=False)`.

**`Queue.get(block=True, timeout=None)`**

   Remove and return an item from the queue.  If optional args *block* is true and
   *timeout* is `None` (the default), block if necessary until an item is available.
   If *timeout* is a positive number, it blocks at most *timeout* seconds and
   raises the `Empty` exception if no item was available within that time.
   Otherwise (*block* is false), return an item if one is immediately available,
   else raise the `Empty` exception (*timeout* is ignored in that case).

   Prior to 3.0 on POSIX systems, and for all versions on Windows, if
   *block* is true and *timeout* is `None`, this operation goes into
   an uninterruptible wait on an underlying lock.  This means that no exceptions
   can occur, and in particular a SIGINT will not trigger a `KeyboardInterrupt`.

   Raises `ShutDown` if the queue has been shut down and is empty, or if
   the queue has been shut down immediately.

**`Queue.get_nowait()`**

   Equivalent to `get(block=False)`.

Two methods are offered to support tracking whether enqueued tasks have been
fully processed by daemon consumer threads.

**`Queue.task_done()`**

   Indicate that a formerly enqueued task is complete.  Used by queue consumer
   threads.  For each `get` used to fetch a task, a subsequent call to
   `task_done` tells the queue that the processing on the task is complete.

   If a `join` is currently blocking, it will resume when all items have been
   processed (meaning that a `task_done` call was received for every item
   that had been `put` into the queue).

   Raises a `ValueError` if called more times than there were items placed in
   the queue.

**`Queue.join()`**

   Blocks until all items in the queue have been gotten and processed.

   The count of unfinished tasks goes up whenever an item is added to the queue.
   The count goes down whenever a consumer thread calls `task_done` to
   indicate that the item was retrieved and all work on it is complete.  When the
   count of unfinished tasks drops to zero, `join` unblocks.

### Waiting for task completion

Example of how to wait for enqueued tasks to be completed:

```python
import threading
import queue

q = queue.Queue()

def worker():
    while True:
        item = q.get()
        print(f'Working on {item}')
        print(f'Finished {item}')
        q.task_done()

# Turn-on the worker thread.
threading.Thread(target=worker, daemon=True).start()

# Send thirty task requests to the worker.
for item in range(30):
    q.put(item)

# Block until all tasks are done.
q.join()
print('All work completed')
```

### Terminating queues

When no longer needed, `Queue` objects can be wound down
until empty or terminated immediately with a hard shutdown.

**`Queue.shutdown(immediate=False)`**

   Put a `Queue` instance into a shutdown mode.

   The queue can no longer grow.
   Future calls to `Queue.put` raise `ShutDown`.
   Currently blocked callers of `Queue.put` will be unblocked
   and will raise `ShutDown` in the formerly blocked thread.

   If *immediate* is false (the default), the queue can be wound
   down normally with `Queue.get` calls to extract tasks
   that have already been loaded.

   And if `Queue.task_done` is called for each remaining task, a
   pending `Queue.join` will be unblocked normally.

   Once the queue is empty, future calls to `Queue.get` will
   raise `ShutDown`.

   If *immediate* is true, the queue is terminated immediately.
   The queue is drained to be completely empty and the count
   of unfinished tasks is reduced by the number of tasks drained.
   If unfinished tasks is zero, callers of `Queue.join`
   are unblocked.  Also, blocked callers of `Queue.get`
   are unblocked and will raise `ShutDown` because the
   queue is empty.

   Use caution when using `Queue.join` with *immediate* set
   to true. This unblocks the join even when no work has been done
   on the tasks, violating the usual invariant for joining a queue.

   New in version 3.13

---
Source: Python documentation, https://docs.python.org/3/library/queue.html. Licence: PSF License 2, examples 0BSD.
