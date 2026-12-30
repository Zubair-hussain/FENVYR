# queue --- A synchronized queue class

**`queue`**

**Source code:** `Lib/queue.py`

--------------

The `queue` module implements multi-producer, multi-consumer queues.
It is especially useful in threaded programming when information must be
exchanged safely between multiple threads.  The `Queue` class in this
module implements all the required locking semantics.

The module implements three types of queue, which differ only in the order in
which the entries are retrieved.  In a `FIFO (first-in, first-out)`
queue, the first tasks added are the first retrieved.  In a
`LIFO (last-in, first-out)` queue, the most recently added entry is
the first retrieved (operating like a stack).  With a priority queue,
the entries are kept sorted (using the `heapq` module) and the
lowest valued entry is retrieved first.

Internally, those three types of queues use locks to temporarily block
competing threads; however, they are not designed to handle reentrancy
within a thread.

In addition, the module implements a "simple"
`FIFO (first-in, first-out)` queue type, `SimpleQueue`, whose
specific implementation provides additional guarantees
in exchange for the smaller functionality.

The `queue` module defines the following classes and exceptions:

**`Queue(maxsize=0)`**

   Constructor for a `FIFO (first-in, first-out)` queue.  *maxsize* is
   an integer that sets the upperbound
   limit on the number of items that can be placed in the queue.  Insertion will
   block once this size has been reached, until queue items are consumed.  If
   *maxsize* is less than or equal to zero, the queue size is infinite.

**`LifoQueue(maxsize=0)`**

   Constructor for a `LIFO (last-in, first-out)` queue.  *maxsize* is
   an integer that sets the upperbound
   limit on the number of items that can be placed in the queue.  Insertion will
   block once this size has been reached, until queue items are consumed.  If
   *maxsize* is less than or equal to zero, the queue size is infinite.

**`PriorityQueue(maxsize=0)`**

   Constructor for a priority queue.  *maxsize* is an integer that sets the upperbound
   limit on the number of items that can be placed in the queue.  Insertion will
   block once this size has been reached, until queue items are consumed.  If
   *maxsize* is less than or equal to zero, the queue size is infinite.

   The lowest valued entries are retrieved first (the lowest valued entry is the
   one that would be returned by `min(entries)`).  A typical pattern for
   entries is a tuple in the form: `(priority_number, data)`.

   If the *data* elements are not comparable, the data can be wrapped in a class
   that ignores the data item and only compares the priority number:

```python
from dataclasses import dataclass, field
from typing import Any

@dataclass(order=True)
class PrioritizedItem:
    priority: int
    item: Any=field(compare=False)
```

**`SimpleQueue()`**

   Constructor for an unbounded `FIFO (first-in, first-out)` queue.
   Simple queues lack advanced functionality such as task tracking.

   Simple queues are `generic` over the type of their items.

   New in version 3.7

**`Empty`**

   Exception raised when non-blocking `Queue.get` (or
   `Queue.get_nowait`) is called
   on a `Queue` object which is empty.

**`Full`**

   Exception raised when non-blocking `Queue.put` (or
   `Queue.put_nowait`) is called
   on a `Queue` object which is full.

**`ShutDown`**

   Exception raised when `Queue.put` or `Queue.get` is called on
   a `Queue` object which has been shut down.

   New in version 3.13

---
Source: Python documentation, https://docs.python.org/3/library/queue.html. Licence: PSF License 2, examples 0BSD.
