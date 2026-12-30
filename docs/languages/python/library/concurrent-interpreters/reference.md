# concurrent.interpreters --- Multiple interpreters in the same process: Reference

This module defines the following functions:

**`list_all()`**

   Return a `list` of `Interpreter` objects,
   one for each existing interpreter.

**`get_current()`**

   Return an `Interpreter` object for the currently running
   interpreter.

**`get_main()`**

   Return an `Interpreter` object for the main interpreter.
   This is the interpreter the runtime created to run the `REPL`
   or the script given at the command-line.  It is usually the only one.

**`create()`**

   Initialize a new (idle) Python interpreter
   and return a `Interpreter` object for it.

**`create_queue(maxsize=0)`**

   Initialize a new cross-interpreter queue and return a `Queue`
   object for it.

   *maxsize* is an integer that sets the upperbound limit on the number of
   items that can be placed in the queue. Insertion will be blocked once this
   size has been reached, until queue items are consumed. If *maxsize* is
   less than or equal to zero, the queue size is infinite.

### Interpreter objects

**`Interpreter(id)`**

   A single interpreter in the current process.

   Generally, `Interpreter` shouldn't be called directly.
   Instead, use `create` or one of the other module functions.

   `Interpreter` objects support the `context manager`
   protocol. Exiting the `with` block calls `close`:

```python
with interpreters.create() as interp:
    interp.exec('print("hello")')
```

   Changed in version 3.16
      Added support for using `Interpreter` objects in
      a `context manager`.

   **`id`**

      (read-only)

      The underlying interpreter's ID.

   **`whence`**

      (read-only)

      A string describing where the interpreter came from.

   **`is_running()`**

      Return `True` if the interpreter is currently executing code
      in its `__main__` module and `False` otherwise.

   **`close()`**

      Finalize and destroy the interpreter.

   **`prepare_main(ns=None, **kwargs)`**

      Bind objects in the interpreter's `__main__` module.

      Some objects are actually shared and some are copied efficiently,
      but most are copied via `pickle`.  See `interp-object-sharing`.

   **`exec(code, /)`**

      Run the given source code in the interpreter (in the current thread).

   **`call(callable, /, *args, **kwargs)`**

      Return the result of running the given function in the
      interpreter (in the current thread).

   **`call_in_thread(callable, /, *args, **kwargs)`**

      Run the given function in the interpreter (in a new thread).

### Exceptions

**`InterpreterError`**

   This exception, a subclass of `Exception`, is raised when
   an interpreter-related error happens.

**`InterpreterNotFoundError`**

   This exception, a subclass of `InterpreterError`, is raised when
   the targeted interpreter no longer exists.

**`ExecutionFailed`**

   This exception, a subclass of `InterpreterError`, is raised when
   the running code raised an uncaught exception.

   **`excinfo`**

      A basic snapshot of the exception raised in the other interpreter.

**`NotShareableError`**

   This exception, a subclass of `TypeError`, is raised when
   an object cannot be sent to another interpreter.

### Communicating Between Interpreters

**`Queue(id)`**

   A wrapper around a low-level, cross-interpreter queue, which
   implements all the methods of `queue.Queue` except for
   `queue.Queue.task_done`, `queue.Queue.join`
   and `queue.Queue.shutdown`.  The underlying queue
   can only be created through `create_queue`.

   Some objects are actually shared and some are copied efficiently,
   but most are copied via `pickle`.  See `interp-object-sharing`.

   **`id`**

      (read-only)

      The queue's ID.

   **`qsize()`**

      Return the number of items in the queue.

   **`empty()`**

      Return `True` if the queue is empty, `False` otherwise.

   **`full()`**

      Return `True` if the queue is full, `False` otherwise.

   **`put(obj, block=True, timeout=None)`**

      Put *obj* into the queue.  If optional args *block* is true and
      *timeout* is `None` (the default), block if necessary until a free
      slot is available.  If *timeout* is a positive number, it blocks at
      most *timeout* seconds and raises the `QueueFull` exception if
      no free slot was available within that time.  Otherwise (*block* is
      false), put an object on the queue if a free slot is immediately
      available, else raise the `QueueFull` exception (*timeout* is
      ignored in that case).

   **`put_nowait(obj)`**

      Equivalent to `put(obj, block=False)`.

   **`get(block=True, timeout=None)`**

      Remove and return an object from the queue.  If optional args *block*
      is true and *timeout* is `None` (the default), block if necessary
      until an object is available.  If *timeout* is a positive number, it
      blocks at most *timeout* seconds and raises the `QueueEmpty`
      exception if no object was available within that time.  Otherwise
      (*block* is false), return an object if one is immediately available,
      else raise the `QueueEmpty` exception (*timeout* is ignored in
      that case).

   **`get_nowait()`**

      Equivalent to `get(block=False)`.

**`QueueEmpty`**

   This exception, a subclass of `queue.Empty`, is raised from
   `Queue.get` and `Queue.get_nowait` when the queue
   is empty.

**`QueueFull`**

   This exception, a subclass of `queue.Full`, is raised from
   `Queue.put` and `Queue.put_nowait` when the queue
   is full.

---
Source: Python documentation, https://docs.python.org/3/library/concurrent.interpreters.html. Licence: PSF License 2, examples 0BSD.
