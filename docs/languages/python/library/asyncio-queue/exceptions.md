# Queues: Exceptions

**`QueueEmpty`**

   This exception is raised when the `Queue.get_nowait` method
   is called on an empty queue.

**`QueueFull`**

   Exception raised when the `Queue.put_nowait` method is called
   on a queue that has reached its *maxsize*.

**`QueueShutDown`**

   Exception raised when `Queue.put`, `Queue.put_nowait`,
   `Queue.get` or `Queue.get_nowait` is called
   on a queue which has been shut down.

   New in version 3.13

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-queue.html. Licence: PSF License 2, examples 0BSD.
