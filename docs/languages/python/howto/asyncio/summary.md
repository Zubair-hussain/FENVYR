# How asyncio works: Summary

In this document, we explored how asyncio works internally. The event
loop is a scheduler which executes the callbacks in its ready queue, and
waits for timers and I/O when there is nothing to run. A task runs its
coroutine until the coroutine awaits on a pending future, and the task is
scheduled again once that future is done. Timers, socket I/O,
cancellation and awaiting on other tasks are all implemented using this
mechanism.

Since the scheduling is cooperative, blocking calls and CPU-bound work
should be offloaded to separate threads so that the event loop can keep
running other tasks. Each thread can run its own event loop, and on the
free-threaded build multiple event loops can run in parallel, which
allows asyncio applications to take advantage of multiple CPU cores.

---
Source: Python documentation, https://docs.python.org/3/howto/asyncio.html. Licence: PSF License 2, examples 0BSD.
