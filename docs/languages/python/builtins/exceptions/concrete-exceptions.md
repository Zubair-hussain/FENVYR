# Built-in Exceptions: Concrete exceptions

The following exceptions are the exceptions that are usually raised.

**`AssertionError`**

   Raised when an `assert` statement fails.

**`AttributeError`**

   Raised when an attribute reference (see `attribute-references`) or
   assignment fails.  (When an object does not support attribute references or
   attribute assignments at all, `TypeError` is raised.)

   The optional *name* and *obj* keyword-only arguments
   set the corresponding attributes:

   **`name`**

      The name of the attribute that was attempted to be accessed.

   **`obj`**

      The object that was accessed for the named attribute.

   When possible, `name` and `obj` are set automatically.

   Changed in version 3.10
      Added the `name` and `obj` attributes.

**`EOFError`**

   Raised when the `input` function hits an end-of-file condition (EOF)
   without reading any data. (Note: the `io.TextIOBase.read` and
   `io.IOBase.readline` methods return an empty string when they hit EOF.)

**`FloatingPointError`**

   Not currently used.

**`GeneratorExit`**

   Raised when a `generator` or `coroutine` is closed;
   see `generator.close` and `coroutine.close`.  It
   directly inherits from `BaseException` instead of `Exception` since
   it is technically not an error.

**`ImportError`**

   Raised when the `import` statement has troubles trying to
   load a module.  Also raised when the "from list" in `from ... import`
   has a name that cannot be found.

   The optional *name* and *path* keyword-only arguments
   set the corresponding attributes:

   **`name`**

      The name of the module that was attempted to be imported.

   **`path`**

      The path to any file which triggered the exception.

   Changed in version 3.3
      Added the `name` and `path` attributes.

**`ModuleNotFoundError`**

   A subclass of `ImportError` which is raised by `import`
   when a module could not be located.  It is also raised when `None`
   is found in `sys.modules`.

   New in version 3.6

**`ImportCycleError`**

   A subclass of `ImportError` which is raised when a lazy import fails
   because it (directly or indirectly) tries to import itself.

   New in version 3.15

**`IndexError`**

   Raised when a sequence subscript is out of range.  (Slice indices are
   silently truncated to fall in the allowed range; if an index is not an
   integer, `TypeError` is raised.)

**`KeyError`**

   Raised when a mapping (dictionary) key is not found in the set of existing keys.

**`KeyboardInterrupt`**

   Raised when the user hits the interrupt key (normally `Control-C` or
   `Delete`).  During execution, a check for interrupts is made
   regularly. The exception inherits from `BaseException` so as to not be
   accidentally caught by code that catches `Exception` and thus prevent
   the interpreter from exiting.

   **Note:**

      Catching a `KeyboardInterrupt` requires special consideration.
      Because it can be raised at unpredictable points, it may, in some
      circumstances, leave the running program in an inconsistent state. It is
      generally best to allow `KeyboardInterrupt` to end the program as
      quickly as possible or avoid raising it entirely. (See
      `handlers-and-exceptions`.)

**`MemoryError`**

   Raised when an operation runs out of memory but the situation may still be
   rescued (by deleting some objects).  The associated value is a string indicating
   what kind of (internal) operation ran out of memory. Note that because of the
   underlying memory management architecture (C's `malloc` function), the
   interpreter may not always be able to completely recover from this situation; it
   nevertheless raises an exception so that a stack traceback can be printed, in
   case a run-away program was the cause.

**`NameError`**

   Raised when a local or global name is not found.  This applies only to
   unqualified names.  The associated value is an error message that includes the
   name that could not be found.

   The optional *name* keyword-only argument sets the attribute:

   **`name`**

      The name of the variable that was attempted to be accessed.

   Changed in version 3.10
      Added the `name` attribute.

**`NotImplementedError`**

   This exception is derived from `RuntimeError`.  In user defined base
   classes, abstract methods should raise this exception when they require
   derived classes to override the method, or while the class is being
   developed to indicate that the real implementation still needs to be added.

   **Note:**

      It should not be used to indicate that an operator or method is not
      meant to be supported at all -- in that case either leave the operator /
      method undefined or, if a subclass, set it to `None`.

   **Caution:**

      `NotImplementedError` and `NotImplemented` are not
      interchangeable. This exception should only be used as described
      above; see `NotImplemented` for details on correct usage of
      the built-in constant.

**`OSError([arg])`**

               OSError(errno, strerror[, filename[, winerror[, filename2]]])

   This exception is raised when a system function returns a system-related
   error, including I/O failures such as "file not found" or "disk full"
   (not for illegal argument types or other incidental errors).

   The second form of the constructor sets the corresponding attributes,
   described below.  The attributes default to `None` if not
   specified.  For backwards compatibility, if three arguments are passed,
   the `BaseException.args` attribute contains only a 2-tuple
   of the first two constructor arguments.

   The constructor often actually returns a subclass of `OSError`, as
   described in OS exceptions below.  The particular subclass depends on
   the final `.errno` value.  This behaviour only occurs when
   constructing `OSError` directly or via an alias, and is not
   inherited when subclassing.

   **`errno`**

      A numeric error code from the C variable `errno`.

   **`winerror`**

      Under Windows, this gives you the native
      Windows error code.  The `.errno` attribute is then an approximate
      translation, in POSIX terms, of that native error code.

      Under Windows, if the *winerror* constructor argument is an integer,
      the `.errno` attribute is determined from the Windows error code,
      and the *errno* argument is ignored.  On other platforms, the
      *winerror* argument is ignored, and the `winerror` attribute
      does not exist.

   **`strerror`**

      The corresponding error message, as provided by the operating system.
      Under POSIX, it is obtained using the C functions `strerror`
      or `strerror_r`; under Windows, `FormatMessage` is used.

   **`filename`**

                  filename2

      For exceptions that involve a file system path (such as `open` or
      `os.unlink`), `filename` is the file name passed to the function.
      For functions that involve two file system paths (such as
      `os.rename`), `filename2` corresponds to the second
      file name passed to the function.

   Changed in version 3.3
      `EnvironmentError`, `IOError`, `WindowsError`,
      `socket.error`, `select.error` and
      `mmap.error` have been merged into `OSError`, and the
      constructor may return a subclass.

   Changed in version 3.4
      The `filename` attribute is now the original file name passed to
      the function, instead of the name encoded to or decoded from the
      `filesystem encoding and error handler`. Also, the *filename2*
      constructor argument and attribute was added.

**`OverflowError`**

   Raised when the result of an arithmetic operation is too large to be
   represented.  This cannot occur for integers (which would rather raise
   `MemoryError` than give up).  However, for historical reasons,
   OverflowError is sometimes raised for integers that are outside a required
   range.   Because of the lack of standardization of floating-point exception
   handling in C, most floating-point operations are not checked.

**`PythonFinalizationError`**

   This exception is derived from `RuntimeError`.  It is raised when
   an operation is blocked during interpreter shutdown also known as
   `Python finalization`.

   Examples of operations which can be blocked with a
   `PythonFinalizationError` during the Python finalization:

   * Creating a new Python thread.
   * `Joining` a running daemon thread.
   * `os.fork`,
   * acquiring a lock such as `threading.Lock`, when it is known that
     the operation would otherwise deadlock.

   See also the `sys.is_finalizing` function.

   New in version 3.13
      Previously, a plain `RuntimeError` was raised.

   Changed in version 3.14

      `threading.Thread.join` can now raise this exception.

   Changed in version 3.15

      This exception may be raised when acquiring `threading.Lock`
      or `threading.RLock`.

**`RecursionError`**

   This exception is derived from `RuntimeError`.  It is raised when the
   interpreter detects that the maximum recursion depth (see
   `sys.getrecursionlimit`) is exceeded.

   New in version 3.5
      Previously, a plain `RuntimeError` was raised.

**`ReferenceError`**

   This exception is raised when a weak reference proxy, created by the
   `weakref.proxy` function, is used to access an attribute of the referent
   after it has been garbage collected. For more information on weak references,
   see the `weakref` module.

**`RuntimeError`**

   Raised when an error is detected that doesn't fall in any of the other
   categories.  The associated value is a string indicating what precisely went
   wrong.

**`StopIteration`**

   Raised by built-in function `next` and an `iterator`\'s
   `iterator.__next__` method to signal that there are no further
   items produced by the iterator.

   **`StopIteration.value`**

      The exception object has a single attribute `value`, which is
      given as an argument when constructing the exception, and defaults
      to `None`.

   When a `generator` or `coroutine` function
   returns, a new `StopIteration` instance is
   raised, and the value returned by the function is used as the
   `value` parameter to the constructor of the exception.

   If a generator code directly or indirectly raises `StopIteration`,
   it is converted into a `RuntimeError` (retaining the
   `StopIteration` as the new exception's cause).

   Changed in version 3.3
      Added `value` attribute and the ability for generator functions to
      use it to return a value.

   Changed in version 3.5
      Introduced the RuntimeError transformation via
      `from __future__ import generator_stop`, see `479`.

   Changed in version 3.7
      Enable `479` for all code by default: a `StopIteration`
      error raised in a generator is transformed into a `RuntimeError`.

**`StopAsyncIteration`**

   Must be raised by `object.__anext__` method of an
   `asynchronous iterator` object to stop the iteration.

   New in version 3.5

**`SyntaxError(message, details)`**

   Raised when the parser encounters a syntax error.  This may occur in an
   `import` statement, in a call to the built-in functions
   `compile`, `exec`,
   or `eval`, or when reading the initial script or standard input
   (also interactively).

   The `str` of the exception instance returns only the error message.
   Details is a tuple whose members are also available as separate attributes.

   **`filename`**

      The name of the file the syntax error occurred in.

   **`lineno`**

      Which line number in the file the error occurred in. This is
      1-indexed: the first line in the file has a `lineno` of 1.

   **`offset`**

      The column in the line where the error occurred. This is
      1-indexed: the first character in the line has an `offset` of 1.

   **`text`**

      The source code text involved in the error.

   **`end_lineno`**

      Which line number in the file the error occurred ends in. This is
      1-indexed: the first line in the file has a `lineno` of 1.

   **`end_offset`**

      The column in the end line where the error occurred finishes. This is
      1-indexed: the first character in the line has an `offset` of 1.

   Changed in version 3.10
      Added the `end_lineno` and `end_offset` attributes.

**`IndentationError`**

   Base class for syntax errors related to incorrect indentation.  This is a
   subclass of `SyntaxError`.

**`TabError`**

   Raised when indentation contains an inconsistent use of tabs and spaces.
   This is a subclass of `IndentationError`.

**`SystemError`**

   Raised when the interpreter finds an internal error, but the situation does not
   look so serious to cause it to abandon all hope. The associated value is a
   string indicating what went wrong (in low-level terms). In `CPython`,
   this could be raised by incorrectly using Python's C API, such as returning
   a `NULL` value without an exception set.

   If you're confident that this exception wasn't your fault, or the fault of
   a package you're using, you should report this to the author or maintainer
   of your Python interpreter.
   Be sure to report the version of the Python interpreter (`sys.version`; it is
   also printed at the start of an interactive Python session), the exact error
   message (the exception's associated value) and if possible the source of the
   program that triggered the error.

**`SystemExit`**

   This exception is raised by the `sys.exit` function.  It inherits from
   `BaseException` instead of `Exception` so that it is not accidentally
   caught by code that catches `Exception`.  This allows the exception to
   properly propagate up and cause the interpreter to exit.  When it is not
   handled, the Python interpreter exits; no stack traceback is printed.  The
   constructor accepts the same optional argument passed to `sys.exit`.
   If the value is an integer, it specifies the system exit status (passed to
   C's `exit` function); if it is `None`, the exit status is zero; if
   it has another type (such as a string), the object's value is printed and
   the exit status is one.

   A call to `sys.exit` is translated into an exception so that clean-up
   handlers (`finally` clauses of `try` statements) can be
   executed, and so that a debugger can execute a script without running the risk
   of losing control.  The `os._exit` function can be used if it is
   absolutely positively necessary to exit immediately (for example, in the child
   process after a call to `os.fork`).

   **`code`**

      The exit status or error message that is passed to the constructor.
      (Defaults to `None`.)

**`TypeError`**

   Raised when an operation or function is applied to an object of inappropriate
   type.  The associated value is a string giving details about the type mismatch.

   This exception may be raised by user code to indicate that an attempted
   operation on an object is not supported, and is not meant to be. If an object
   is meant to support a given operation but has not yet provided an
   implementation, `NotImplementedError` is the proper exception to raise.

   Passing arguments of the wrong type (e.g. passing a `list` when an
   `int` is expected) should result in a `TypeError`, but passing
   arguments with the wrong value (e.g. a number outside expected boundaries)
   should result in a `ValueError`.

**`UnboundLocalError`**

   Raised when a reference is made to a local variable in a function or method, but
   no value has been bound to that variable.  This is a subclass of
   `NameError`.

**`UnicodeError`**

   Raised when a Unicode-related encoding or decoding error occurs.  It is a
   subclass of `ValueError`.

   `UnicodeError` has attributes that describe the encoding or decoding
   error.  For example, `err.object[err.start:err.end]` gives the particular
   invalid input that the codec failed on.

   **`encoding`**

       The name of the encoding that raised the error.

   **`reason`**

       A string describing the specific codec error.

   **`object`**

       The object the codec was attempting to encode or decode.

   **`start`**

       The first index of invalid data in `object`.

       This value should not be negative as it is interpreted as an
       absolute offset but this constraint is not enforced at runtime.

   **`end`**

       The index after the last invalid data in `object`.

       This value should not be negative as it is interpreted as an
       absolute offset but this constraint is not enforced at runtime.

**`UnicodeEncodeError`**

   Raised when a Unicode-related error occurs during encoding.  It is a subclass of
   `UnicodeError`.

**`UnicodeDecodeError`**

   Raised when a Unicode-related error occurs during decoding.  It is a subclass of
   `UnicodeError`.

**`UnicodeTranslateError`**

   Raised when a Unicode-related error occurs during translating.  It is a subclass
   of `UnicodeError`.

**`ValueError`**

   Raised when an operation or function receives an argument that has the
   right type but an inappropriate value, and the situation is not described by a
   more precise exception such as `IndexError`.

**`ZeroDivisionError`**

   Raised when the second argument of a division or modulo operation is zero.  The
   associated value is a string indicating the type of the operands and the
   operation.

The following exceptions are kept for compatibility with previous versions;
starting from Python 3.3, they are aliases of `OSError`.

**`EnvironmentError`**

**`IOError`**

**`WindowsError`**

   Only available on Windows.

### OS exceptions

The following exceptions are subclasses of `OSError`, they get raised
depending on the system error code.

**`BlockingIOError`**

   Raised when an operation would block on an object (e.g. socket) set
   for non-blocking operation.
   Corresponds to `errno` `errno.EAGAIN`, `errno.EALREADY`,
   `errno.EWOULDBLOCK` and `errno.EINPROGRESS`.

   In addition to those of `OSError`, `BlockingIOError` can have
   one more attribute:

   **`characters_written`**

      An integer containing the number of **bytes** written to the stream
      before it blocked. This attribute is available when using the
      buffered I/O classes from the `io` module.

**`ChildProcessError`**

   Raised when an operation on a child process failed.
   Corresponds to `errno` `errno.ECHILD`.

**`ConnectionError`**

   A base class for connection-related issues.

   Subclasses are `BrokenPipeError`, `ConnectionAbortedError`,
   `ConnectionRefusedError` and `ConnectionResetError`.

**`BrokenPipeError`**

   A subclass of `ConnectionError`, raised when trying to write on a
   pipe while the other end has been closed, or trying to write on a socket
   which has been shutdown for writing.
   Corresponds to `errno` `errno.EPIPE` and `errno.ESHUTDOWN`.

**`ConnectionAbortedError`**

   A subclass of `ConnectionError`, raised when a connection attempt
   is aborted by the peer.
   Corresponds to `errno` `errno.ECONNABORTED`.

**`ConnectionRefusedError`**

   A subclass of `ConnectionError`, raised when a connection attempt
   is refused by the peer.
   Corresponds to `errno` `errno.ECONNREFUSED`.

**`ConnectionResetError`**

   A subclass of `ConnectionError`, raised when a connection is
   reset by the peer.
   Corresponds to `errno` `errno.ECONNRESET`.

**`FileExistsError`**

   Raised when trying to create a file or directory which already exists.
   Corresponds to `errno` `errno.EEXIST`.

**`FileNotFoundError`**

   Raised when a file or directory is requested but doesn't exist.
   Corresponds to `errno` `errno.ENOENT`.

**`InterruptedError`**

   Raised when a system call is interrupted by an incoming signal.
   Corresponds to `errno` `errno.EINTR`.

   Changed in version 3.5
      Python now retries system calls when a syscall is interrupted by a
      signal, except if the signal handler raises an exception (see `475`
      for the rationale), instead of raising `InterruptedError`.

**`IsADirectoryError`**

   Raised when a file operation (such as `os.remove`) is requested
   on a directory.
   Corresponds to `errno` `errno.EISDIR`.

**`NotADirectoryError`**

   Raised when a directory operation (such as `os.listdir`) is requested on
   something which is not a directory.  On most POSIX platforms, it may also be
   raised if an operation attempts to open or traverse a non-directory file as if
   it were a directory.
   Corresponds to `errno` `errno.ENOTDIR`.

**`PermissionError`**

   Raised when trying to run an operation without the adequate access
   rights - for example filesystem permissions.
   Corresponds to `errno` `errno.EACCES`,
   `errno.EPERM`, and `errno.ENOTCAPABLE`.

   Changed in version 3.11.1
      WASI's `errno.ENOTCAPABLE` is now mapped to
      `PermissionError`.

**`ProcessLookupError`**

   Raised when a given process doesn't exist.
   Corresponds to `errno` `errno.ESRCH`.

**`TimeoutError`**

   Raised when a system function timed out at the system level.
   Corresponds to `errno` `errno.ETIMEDOUT`.

New in version 3.3
   All the above `OSError` subclasses were added.

**See also:**

   `3151` - Reworking the OS and IO exception hierarchy

---
Source: Python documentation, https://docs.python.org/3/builtins/exceptions.html. Licence: PSF License 2, examples 0BSD.
