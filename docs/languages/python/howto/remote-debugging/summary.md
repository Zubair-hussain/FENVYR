# Remote debugging attachment protocol: Summary

To inject and execute a Python script in a remote process:

1. Locate the `PyRuntime` structure in the target process’s memory.
2. Read and validate the `_Py_DebugOffsets` structure at the beginning of
   `PyRuntime`.
3. Use the offsets to locate a valid `PyThreadState`.
4. Write the path to a Python script into `debugger_script_path`.
5. Set the `debugger_pending_call` flag to `1`.
6. Set `_PY_EVAL_PLEASE_STOP_BIT` in the `eval_breaker` field.
7. Resume the process (if suspended). The script will execute at the next safe
   evaluation point.

---
Source: Python documentation, https://docs.python.org/3/howto/remote_debugging.html. Licence: PSF License 2, examples 0BSD.
