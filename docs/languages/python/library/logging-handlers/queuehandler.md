# logging.handlers --- Logging handlers: QueueHandler

New in version 3.2

The `QueueHandler` class, located in the `logging.handlers` module,
supports sending logging messages to a queue, such as those implemented in the
`queue` or `multiprocessing` modules.

Along with the `QueueListener` class, `QueueHandler` can be used
to let handlers do their work on a separate thread from the one which does the
logging. This is important in web applications and also other service
applications where threads servicing clients need to respond as quickly as
possible, while any potentially slow operations (such as sending an email via
`SMTPHandler`) are done on a separate thread.

**`QueueHandler(queue)`**

   Returns a new instance of the `QueueHandler` class. The instance is
   initialized with the queue to send messages to. The *queue* can be any
   queue-like object; it's used as-is by the `enqueue` method, which
   needs to know how to send messages to it. The queue is not *required* to
   have the task tracking API, which means that you can use
   `queue.SimpleQueue` instances for *queue*.

   **Note:** If you are using `multiprocessing`, you should avoid using
      `queue.SimpleQueue` and instead use `multiprocessing.Queue`.

   **Warning:**

      The `multiprocessing` module uses an internal logger created and
      accessed via `multiprocessing.get_logger`.
      `multiprocessing.Queue` will log `DEBUG` level messages upon
      items being queued. If those log messages are processed by a
      `QueueHandler` using the same `multiprocessing.Queue` instance,
      it will cause a deadlock or infinite recursion.

   **`emit(record)`**

      Enqueues the result of preparing the LogRecord. Should an exception
      occur (e.g. because a bounded queue has filled up), the
      `logging.Handler.handleError` method is called to handle the
      error. This can result in the record silently being dropped (if
      `logging.raiseExceptions` is `False`) or a message printed to
      `sys.stderr` (if `logging.raiseExceptions` is `True`).

   **`prepare(record)`**

      Prepares a record for queuing. The object returned by this
      method is enqueued.

      The base implementation formats the record to merge the message,
      arguments, exception and stack information, if present.  It also removes
      unpickleable items from the record in-place. Specifically, it overwrites
      the record's `msg` and `message` attributes with the merged
      message (obtained by calling the handler's `format` method), and
      sets the `args`, `exc_info` and `exc_text` attributes
      to `None`.

      You might want to override this method if you want to convert
      the record to a dict or JSON string, or send a modified copy
      of the record while leaving the original intact.

      **Note:** The base implementation formats the message with arguments, sets
         the `message` and `msg` attributes to the formatted message and
         sets the `args` and `exc_text` attributes to `None` to allow
         pickling and to prevent further attempts at formatting. This means
         that a handler on the `QueueListener` side won't have the
         information to do custom formatting, e.g. of exceptions. You may wish
         to subclass `QueueHandler` and override this method to e.g. avoid
         setting `exc_text` to `None`. Note that the `message` / `msg`
         / `args` changes are related to ensuring the record is pickleable,
         and you might or might not be able to avoid doing that depending on
         whether your `args` are pickleable. (Note that you may have to
         consider not only your own code but also code in any libraries that
         you use.)

   **`enqueue(record)`**

      Enqueues the record on the queue using `put_nowait()`; you may
      want to override this if you want to use blocking behaviour, or a
      timeout, or a customized queue implementation.

   **`listener`**

      When created via configuration using `logging.config.dictConfig`, this
      attribute will contain a `QueueListener` instance for use with this
      handler. Otherwise, it will be `None`.

      New in version 3.12

---
Source: Python documentation, https://docs.python.org/3/library/logging.handlers.html. Licence: PSF License 2, examples 0BSD.
