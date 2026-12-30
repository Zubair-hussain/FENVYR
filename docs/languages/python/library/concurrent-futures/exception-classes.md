# concurrent.futures --- Launching parallel tasks: Exception classes

**`CancelledError`**

   Raised when a future is cancelled.

**`TimeoutError`**

   A deprecated alias of `TimeoutError`,
   raised when a future operation exceeds the given timeout.

   Changed in version 3.11

      This class was made an alias of `TimeoutError`.

**`BrokenExecutor`**

   Derived from `RuntimeError`, this exception class is raised
   when an executor is broken for some reason, and cannot be used
   to submit or execute new tasks.

   New in version 3.7

**`InvalidStateError`**

   Raised when an operation is performed on a future that is not allowed
   in the current state.

   New in version 3.8

**`BrokenThreadPool`**

   Derived from `concurrent.futures.BrokenExecutor`, this exception
   class is raised when one of the workers
   of a `concurrent.futures.ThreadPoolExecutor`
   has failed initializing.

   New in version 3.7

**`BrokenInterpreterPool`**

   Derived from `concurrent.futures.thread.BrokenThreadPool`,
   this exception class is raised when one of the workers
   of a `concurrent.futures.InterpreterPoolExecutor`
   has failed initializing.

   New in version 3.14

**`BrokenProcessPool`**

   Derived from `concurrent.futures.BrokenExecutor` (formerly
   `RuntimeError`), this exception class is raised when one of the
   workers of a `concurrent.futures.ProcessPoolExecutor`
   has terminated in a non-clean
   fashion (for example, if it was killed from the outside).

   New in version 3.3

---
Source: Python documentation, https://docs.python.org/3/library/concurrent.futures.html. Licence: PSF License 2, examples 0BSD.
