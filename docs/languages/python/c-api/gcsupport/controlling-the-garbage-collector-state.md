# Supporting Cyclic Garbage Collection: Controlling the Garbage Collector State

The C-API provides the following functions for controlling
garbage collection runs.

**`Py_ssize_t PyGC_Collect(void)`**

   Perform a full garbage collection, if the garbage collector is enabled.
   (Note that `gc.collect` runs it unconditionally.)

   Returns the number of collected + unreachable objects which cannot
   be collected.
   If the garbage collector is disabled or already collecting,
   returns `0` immediately.
   Errors during garbage collection are passed to `sys.unraisablehook`.
   This function does not raise exceptions.

**`int PyGC_Enable(void)`**

   Enable the garbage collector: similar to `gc.enable`.
   Returns the previous state, 0 for disabled and 1 for enabled.

   New in version 3.10

**`int PyGC_Disable(void)`**

   Disable the garbage collector: similar to `gc.disable`.
   Returns the previous state, 0 for disabled and 1 for enabled.

   New in version 3.10

**`int PyGC_IsEnabled(void)`**

   Query the state of the garbage collector: similar to `gc.isenabled`.
   Returns the current state, 0 for disabled and 1 for enabled.

   New in version 3.10

---
Source: Python documentation, https://docs.python.org/3/c-api/gcsupport.html. Licence: PSF License 2, examples 0BSD.
