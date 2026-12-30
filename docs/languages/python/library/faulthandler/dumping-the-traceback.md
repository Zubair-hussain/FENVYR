# faulthandler --- Dump the Python traceback: Dumping the traceback

**`dump_traceback(file=sys.stderr, all_threads=True, *, max_threads=100)`**

   Dump the tracebacks of all threads into *file*. If *all_threads* is
   `False`, dump only the current thread. *max_threads* caps the number
   of threads dumped.

   **See also:** `traceback.print_tb`, which can be used to print a traceback object.

   Changed in version 3.5
      Added support for passing file descriptor to this function.

   Changed in version 3.15
      Added the *max_threads* keyword argument.

---
Source: Python documentation, https://docs.python.org/3/library/faulthandler.html. Licence: PSF License 2, examples 0BSD.
