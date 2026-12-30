# Exception Handling: Signal Handling

**`int PyErr_CheckSignals()`**

   Handle external interruptions, such as signals or activating a debugger,
   whose processing has been delayed until it is safe
   to run Python code and/or raise exceptions.

   For example, pressing `Ctrl-C` causes a terminal to send the
   `signal.SIGINT` signal.
   This function executes the corresponding Python signal handler, which,
   by default, raises the `KeyboardInterrupt` exception.

   `PyErr_CheckSignals` should be called by long-running C code
   frequently enough so that the response appears immediate to humans.

   On the `free-threaded build`, calling this function also allows some
   memory freed by other threads to be reclaimed. Long-running C code that never
   calls this function delays some reclamations until it returns to Python
   code, potentially increasing memory use.

   Handlers invoked by this function currently include:

   - Signal handlers, including Python functions registered using
     the `signal` module.

     Signal handlers are only run in the main thread of the main interpreter.

     (This is where the function got the name: originally, signals
     were the only way to interrupt the interpreter.)

   - Running the garbage collector, if necessary.

   - Executing a pending `remote debugger` script.

   - Raise the exception set by `PyThreadState_SetAsyncExc`.

   If any handler raises an exception, immediately return `-1` with that
   exception set.
   Any remaining interruptions are left to be processed on the next
   `PyErr_CheckSignals()` invocation, if appropriate.

   If all handlers finish successfully, or there are no handlers to run,
   return `0`.

   Changed in version 3.12
      This function may now invoke the garbage collector.

   Changed in version 3.14
      This function may now execute a remote debugger script, if remote
      debugging is enabled.

   Changed in version 3.15
      The exception set by `PyThreadState_SetAsyncExc` is now raised.

   Changed in version next
      On the free-threaded build, this function now allows memory freed by
      other threads to be released.

**`void PyErr_SetInterrupt()`**

   Simulate the effect of a `SIGINT` signal arriving.
   This is equivalent to `PyErr_SetInterruptEx(SIGINT)`.

   **Note:**
      This function is async-signal-safe.  It can be called without
      an `attached thread state` and from a C signal handler.

**`int PyErr_SetInterruptEx(int signum)`**

   Simulate the effect of a signal arriving. The next time
   `PyErr_CheckSignals` is called,  the Python signal handler for
   the given signal number will be called.

   This function can be called by C code that sets up its own signal handling
   and wants Python signal handlers to be invoked as expected when an
   interruption is requested (for example when the user presses Ctrl-C
   to interrupt an operation).

   If the given signal isn't handled by Python (it was set to
   `signal.SIG_DFL` or `signal.SIG_IGN`), it will be ignored.

   If *signum* is outside of the allowed range of signal numbers, `-1`
   is returned.  Otherwise, `0` is returned.  The error indicator is
   never changed by this function.

   **Note:**
      This function is async-signal-safe.  It can be called without
      an `attached thread state` and from a C signal handler.

   New in version 3.10

**`int PySignal_SetWakeupFd(int fd)`**

   This utility function specifies a file descriptor to which the signal number
   is written as a single byte whenever a signal is received. *fd* must be
   non-blocking. It returns the previous such file descriptor.

   The value `-1` disables the feature; this is the initial state.
   This is equivalent to `signal.set_wakeup_fd` in Python, but without any
   error checking.  *fd* should be a valid file descriptor.  The function should
   only be called from the main thread.

   Changed in version 3.5
      On Windows, the function now also supports socket handles.

---
Source: Python documentation, https://docs.python.org/3/c-api/exceptions.html. Licence: PSF License 2, examples 0BSD.
