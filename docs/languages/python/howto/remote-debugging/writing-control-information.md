# Remote debugging attachment protocol: Writing control information

Once a valid `PyThreadState` structure has been identified, the debugger may
modify control fields within it to schedule the execution of a specified Python
script. These control fields are checked periodically by the interpreter, and
when set correctly, they trigger the execution of remote code at a safe point
in the evaluation loop.

Each `PyThreadState` contains a `_PyRemoteDebuggerSupport` structure used
for communication between the debugger and the interpreter. The locations of
its fields are defined by the `_Py_DebugOffsets` structure and include the
following:

- `debugger_script_path`: A fixed-size buffer that holds the full path to a
  Python source file (`.py`).  This file must be accessible and readable by
  the target process when execution is triggered.

- `debugger_pending_call`: An integer flag. Setting this to `1` tells the
  interpreter that a script is ready to be executed.

- `eval_breaker`: A field checked by the interpreter during execution.
  Setting bit 5 (`_PY_EVAL_PLEASE_STOP_BIT`, value `1U << 5`) in this
  field causes the interpreter to pause and check for debugger activity.

To complete the injection, the debugger must perform the following steps:

1. Write the full script path into the `debugger_script_path` buffer.
2. Set `debugger_pending_call` to `1`.
3. Read the current value of `eval_breaker`, set bit 5
   (`_PY_EVAL_PLEASE_STOP_BIT`), and write the updated value back. This
   signals the interpreter to check for debugger activity.

The following is an example implementation:

```python
def inject_script(
    pid: int,
    thread_state_addr: int,
    debug_offsets: DebugOffsets,
    script_path: str
) -> None:
    # Compute the base offset of _PyRemoteDebuggerSupport
    support_base = (
        thread_state_addr +
        debug_offsets.debugger_support.remote_debugger_support
    )

    # Step 1: Write the script path into debugger_script_path
    script_path_ptr = (
        support_base +
        debug_offsets.debugger_support.debugger_script_path
    )
    write_string(pid, script_path_ptr, script_path)

    # Step 2: Set debugger_pending_call to 1
    pending_ptr = (
        support_base +
        debug_offsets.debugger_support.debugger_pending_call
    )
    write_int(pid, pending_ptr, 1)

    # Step 3: Set _PY_EVAL_PLEASE_STOP_BIT (bit 5, value 1 << 5) in
    # eval_breaker
    eval_breaker_ptr = (
        thread_state_addr +
        debug_offsets.debugger_support.eval_breaker
    )
    breaker = read_int(pid, eval_breaker_ptr)
    breaker |= (1 << 5)
    write_int(pid, eval_breaker_ptr, breaker)
```

Once these fields are set, the debugger may resume the process (if it was
suspended).  The interpreter will process the request at the next safe
evaluation point, load the script from disk, and execute it.

It is the responsibility of the debugger to ensure that the script file remains
present and accessible to the target process during execution.

**Note:**

   Script execution is asynchronous. The script file cannot be deleted
   immediately after injection. The debugger should wait until the injected
   script has produced an observable effect before removing the file.
   This effect depends on what the script is designed to do. For example,
   a debugger might wait until the remote process connects back to a socket
   before removing the script. Once such an effect is observed, it is safe to
   assume the file is no longer needed.

---
Source: Python documentation, https://docs.python.org/3/howto/remote_debugging.html. Licence: PSF License 2, examples 0BSD.
