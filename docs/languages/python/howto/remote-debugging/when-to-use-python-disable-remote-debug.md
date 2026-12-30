# Remote debugging attachment protocol: When to use PYTHON_DISABLE_REMOTE_DEBUG

The environment variable `PYTHON_DISABLE_REMOTE_DEBUG` (and the
equivalent `-X disable-remote-debug` flag) allows operators to disable
the in-process side of the protocol as a **defence-in-depth** measure.  This
may be useful in hardened or sandboxed deployment environments where no
debugging or profiling of the process is expected and reducing attack surface
is a priority, even though the OS-level privilege checks already prevent
unprivileged access.

Setting this variable does **not** affect other OS-level debugging interfaces
(`ptrace`, `/proc`, `task_for_pid`, etc.), which remain available
according to their own permission models.

---
Source: Python documentation, https://docs.python.org/3/howto/remote_debugging.html. Licence: PSF License 2, examples 0BSD.
