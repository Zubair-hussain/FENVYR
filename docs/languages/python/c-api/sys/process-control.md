# Operating System Utilities: Process Control

**`void Py_FatalError(const char *message)`**

   Print a fatal error message and kill the process.  No cleanup is performed.
   This function should only be invoked when a condition is detected that would
   make it dangerous to continue using the Python interpreter; e.g., when the
   object administration appears to be corrupted.  On Unix, the standard C library
   function `abort` is called which will attempt to produce a `core`
   file.

   The `Py_FatalError()` function is replaced with a macro which logs
   automatically the name of the current function, unless the
   `Py_LIMITED_API` macro is defined.

   Changed in version 3.9
      Log the function name automatically.

**`void Py_Exit(int status)`**

   Exit the current process.  This calls `Py_FinalizeEx` and then calls the
   standard C library function `exit(status)`.  If `Py_FinalizeEx`
   indicates an error, the exit status is set to 120.

   Changed in version 3.6
      Errors from finalization no longer ignored.

**`int Py_AtExit(void (*func) ())`**

   Register a cleanup function to be called by `Py_FinalizeEx`.  The cleanup
   function will be called with no arguments and should return no value.  At most
   32 cleanup functions can be registered.  When the registration is successful,
   `Py_AtExit` returns `0`; on failure, it returns `-1`.  The cleanup
   function registered last is called first. Each cleanup function will be called
   at most once.  Since Python's internal finalization will have completed before
   the cleanup function, no Python APIs should be called by *func*.

   **See also:**

      `PyUnstable_AtExit` for passing a `void *data` argument.

---
Source: Python documentation, https://docs.python.org/3/c-api/sys.html. Licence: PSF License 2, examples 0BSD.
