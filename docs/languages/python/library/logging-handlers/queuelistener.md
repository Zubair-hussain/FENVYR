# logging.handlers --- Logging handlers: QueueListener

New in version 3.2

The `QueueListener` class, located in the `logging.handlers`
module, supports receiving logging messages from a queue, such as those
implemented in the `queue` or `multiprocessing` modules. The
messages are received from a queue in an internal thread and passed, on
the same thread, to one or more handlers for processing. While
`QueueListener` is not itself a handler, it is documented here
because it works hand-in-hand with `QueueHandler`.

Along with the `QueueHandler` class, `QueueListener` can be used
to let handlers do their work on a separate thread from the one which does the
logging. This is important in web applications and also other service
applications where threads servicing clients need to respond as quickly as
possible, while any potentially slow operations (such as sending an email via
`SMTPHandler`) are done on a separate thread.

**`QueueListener(queue, *handlers, respect_handler_level=False)`**

   Returns a new instance of the `QueueListener` class. The instance is
   initialized with the queue to send messages to and a list of handlers which
   will handle entries placed on the queue. The queue can be any queue-like
   object; it's passed as-is to the `dequeue` method, which needs
   to know how to get messages from it. The queue is not *required* to have the
   task tracking API (though it's used if available), which means that you can
   use `queue.SimpleQueue` instances for *queue*.

   **Note:** If you are using `multiprocessing`, you should avoid using
      `queue.SimpleQueue` and instead use `multiprocessing.Queue`.

   If `respect_handler_level` is `True`, a handler's level is respected
   (compared with the level for the message) when deciding whether to pass
   messages to that handler; otherwise, the behaviour is as in previous Python
   versions - to always pass each message to each handler.

   Changed in version 3.5
      The `respect_handler_level` argument was added.

   Changed in version 3.14
      `QueueListener` can now be used as a context manager via
      `with`. When entering the context, the listener is started. When
      exiting the context, the listener is stopped.
      `contextmanager.__enter__` returns the
      `QueueListener` object.

   **`dequeue(block)`**

      Dequeues a record and return it, optionally blocking.

      The base implementation uses `get()`. You may want to override this
      method if you want to use timeouts or work with custom queue
      implementations.

   **`prepare(record)`**

      Prepare a record for handling.

      This implementation just returns the passed-in record. You may want to
      override this method if you need to do any custom marshalling or
      manipulation of the record before passing it to the handlers.

   **`handle(record)`**

      Handle a record.

      This just loops through the handlers offering them the record
      to handle. The actual object passed to the handlers is that which
      is returned from `prepare`.

   **`start()`**

      Starts the listener.

      This starts up a background thread to monitor the queue for
      LogRecords to process.

      Changed in version 3.14
         Raises `RuntimeError` if called and the listener is already
         running.

   **`stop()`**

      Stops the listener.

      This asks the thread to terminate, and then waits for it to do so.
      Note that if you don't call this before your application exits, there
      may be some records still left on the queue, which won't be processed.

   **`enqueue_sentinel()`**

      Writes a sentinel to the queue to tell the listener to quit. This
      implementation uses `put_nowait()`.  You may want to override this
      method if you want to use timeouts or work with custom queue
      implementations.

      New in version 3.3

**See also:**

   Module `logging`
      API reference for the logging module.

   Module `logging.config`
      Configuration API for the logging module.

---
Source: Python documentation, https://docs.python.org/3/library/logging.handlers.html. Licence: PSF License 2, examples 0BSD.
