# Instrumenting CPython with DTrace and SystemTap: Available static markers

This marker indicates that execution of a Python function has begun.
   It is only triggered for pure-Python (bytecode) functions.

   The filename, function name, and line number are provided back to the
   tracing script as positional arguments, which must be accessed using
   `$arg1`, `$arg2`, `$arg3`:

       * `$arg1` : `(const char *)` filename, accessible using `user_string($arg1)`

       * `$arg2` : `(const char *)` function name, accessible using
         `user_string($arg2)`

       * `$arg3` : `int` line number

   This marker is the converse of `function__entry`, and indicates that
   execution of a Python function has ended (either via `return`, or via an
   exception).  It is only triggered for pure-Python (bytecode) functions.

   The arguments are the same as for `function__entry`

   This marker indicates a Python line is about to be executed.  It is
   the equivalent of line-by-line tracing with a Python profiler.  It is
   not triggered within C functions.

   The arguments are the same as for `function__entry`.

   Fires when the Python interpreter starts a garbage collection cycle.
   `arg0` is the generation to scan, like `gc.collect`.

   Fires when the Python interpreter finishes a garbage collection
   cycle. `arg0` is the number of collected objects.

   Fires before `importlib` attempts to find and load the module.
   `arg0` is the module name.

   New in version 3.7

   Fires after `importlib`'s find_and_load function is called.
   `arg0` is the module name, `arg1` indicates if module was
   successfully loaded.

   New in version 3.7

   Fires when `sys.audit` or `PySys_Audit` is called.
   `arg0` is the event name as C string, `arg1` is a `PyObject`
   pointer to a tuple object.

   New in version 3.8

### C Entry Points

To simplify triggering of DTrace markers, Python's C API comes with a number
of helper functions that mirror each static marker. On builds of Python without
DTrace enabled, these do nothing.

In general, it is not necessary to call these yourself, as Python will do
it for you.

   * * C API Function
     * Static Marker
     * Notes
   * * .. c:function:: void PyDTrace_LINE(const char *arg0, const char *arg1, int arg2)
     * `line`
     *
   * * .. c:function:: void PyDTrace_FUNCTION_ENTRY(const char *arg0, const char *arg1, int arg2)
     * `function__entry`
     *
   * * .. c:function:: void PyDTrace_FUNCTION_RETURN(const char *arg0, const char *arg1, int arg2)
     * `function__return`
     *
   * * .. c:function:: void PyDTrace_GC_START(int arg0)
     * `gc__start`
     *
   * * .. c:function:: void PyDTrace_GC_DONE(Py_ssize_t arg0)
     * `gc__done`
     *
   * * .. c:function:: void PyDTrace_INSTANCE_NEW_START(int arg0)
     * `instance__new__start`
     * Not used by Python
   * * .. c:function:: void PyDTrace_INSTANCE_NEW_DONE(int arg0)
     * `instance__new__done`
     * Not used by Python
   * * .. c:function:: void PyDTrace_INSTANCE_DELETE_START(int arg0)
     * `instance__delete__start`
     * Not used by Python
   * * .. c:function:: void PyDTrace_INSTANCE_DELETE_DONE(int arg0)
     * `instance__delete__done`
     * Not used by Python
   * * .. c:function:: void PyDTrace_IMPORT_FIND_LOAD_START(const char *arg0)
     * `import__find__load__start`
     *
   * * .. c:function:: void PyDTrace_IMPORT_FIND_LOAD_DONE(const char *arg0, int arg1)
     * `import__find__load__done`
     *
   * * .. c:function:: void PyDTrace_AUDIT(const char *arg0, void *arg1)
     * `audit`
     *

### C Probing Checks

**`int PyDTrace_LINE_ENABLED(void)`**

**`int PyDTrace_FUNCTION_ENTRY_ENABLED(void)`**

**`int PyDTrace_FUNCTION_RETURN_ENABLED(void)`**

**`int PyDTrace_GC_START_ENABLED(void)`**

**`int PyDTrace_GC_DONE_ENABLED(void)`**

**`int PyDTrace_INSTANCE_NEW_START_ENABLED(void)`**

**`int PyDTrace_INSTANCE_NEW_DONE_ENABLED(void)`**

**`int PyDTrace_INSTANCE_DELETE_START_ENABLED(void)`**

**`int PyDTrace_INSTANCE_DELETE_DONE_ENABLED(void)`**

**`int PyDTrace_IMPORT_FIND_LOAD_START_ENABLED(void)`**

**`int PyDTrace_IMPORT_FIND_LOAD_DONE_ENABLED(void)`**

**`int PyDTrace_AUDIT_ENABLED(void)`**

   All calls to `PyDTrace` functions must be guarded by a call to one
   of these functions. This allows Python to minimize performance impact
   when probing is disabled.

   On builds without DTrace enabled, these functions do nothing and return
   `0`.

---
Source: Python documentation, https://docs.python.org/3/howto/instrumentation.html. Licence: PSF License 2, examples 0BSD.
