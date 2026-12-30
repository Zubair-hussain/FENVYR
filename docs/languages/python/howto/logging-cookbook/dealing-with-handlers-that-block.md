# Logging cookbook: Dealing with handlers that block

Sometimes you have to get your logging handlers to do their work without
blocking the thread you're logging from. This is common in web applications,
though of course it also occurs in other scenarios.

A common culprit which demonstrates sluggish behaviour is the
`SMTPHandler`: sending emails can take a long time, for a
number of reasons outside the developer's control (for example, a poorly
performing mail or network infrastructure). But almost any network-based
handler can block: Even a `SocketHandler` operation may do a
DNS query under the hood which is too slow (and this query can be deep in the
socket library code, below the Python layer, and outside your control).

One solution is to use a two-part approach. For the first part, attach only a
`QueueHandler` to those loggers which are accessed from
performance-critical threads. They simply write to their queue, which can be
sized to a large enough capacity or initialized with no upper bound to their
size. The write to the queue will typically be accepted quickly. If a bounded
queue is full, `QueueHandler` calls `logging.Handler.handleError`
with the record. If you are a library developer who has performance-critical
threads in their code, be sure to document this (together with a suggestion to
attach only `QueueHandlers` to your loggers) for the benefit of other
developers who will use your code.

The second part of the solution is `QueueListener`, which has been
designed as the counterpart to `QueueHandler`.  A
`QueueListener` is very simple: it's passed a queue and some handlers,
and it fires up an internal thread which listens to its queue for LogRecords
sent from `QueueHandlers` (or any other source of `LogRecords`, for that
matter). The `LogRecords` are removed from the queue and passed to the
handlers for processing.

The advantage of having a separate `QueueListener` class is that you
can use the same instance to service multiple `QueueHandlers`. This is more
resource-friendly than, say, having threaded versions of the existing handler
classes, which would eat up one thread per handler for no particular benefit.

An example of using these two classes follows (imports omitted):

```python
que = queue.Queue(-1)  # no limit on size
queue_handler = QueueHandler(que)
handler = logging.StreamHandler()
listener = QueueListener(que, handler)
root = logging.getLogger()
root.addHandler(queue_handler)
formatter = logging.Formatter('%(threadName)s: %(message)s')
handler.setFormatter(formatter)
listener.start()
# The log output will display the thread which generated
# the event (the main thread) rather than the internal
# thread which monitors the internal queue. This is what
# you want to happen.
root.warning('Look out!')
listener.stop()
```

which, when run, will produce:

```none
MainThread: Look out!
```

**Note:** Although the earlier discussion wasn't specifically talking about
   async code, but rather about slow logging handlers, it should be noted that
   when logging from async code, network and even file handlers could lead to
   problems (blocking the event loop) because some logging is done from
   `asyncio` internals. It might be best, if any async code is used in an
   application, to use the above approach for logging, so that any blocking code
   runs only in the `QueueListener` thread.

Changed in version 3.5
   Prior to Python 3.5, the `QueueListener` always passed every message
   received from the queue to every handler it was initialized with. (This was
   because it was assumed that level filtering was all done on the other side,
   where the queue is filled.) From 3.5 onwards, this behaviour can be changed
   by passing a keyword argument `respect_handler_level=True` to the
   listener's constructor. When this is done, the listener compares the level
   of each message with the handler's level, and only passes a message to a
   handler if it's appropriate to do so.

Changed in version 3.14
   The `QueueListener` can be started (and stopped) via the
   `with` statement. For example:

```python
with QueueListener(que, handler) as listener:
    # The queue listener automatically starts
    # when the 'with' block is entered.
    pass
# The queue listener automatically stops once
# the 'with' block is exited.
```

---
Source: Python documentation, https://docs.python.org/3/howto/logging-cookbook.html. Licence: PSF License 2, examples 0BSD.
