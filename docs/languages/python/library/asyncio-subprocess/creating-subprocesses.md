# Subprocesses: Creating Subprocesses

**`create_subprocess_exec(program, *args, stdin=None, \`**

                 stdout=None, stderr=None, limit=65536, **kwds)

   Create a subprocess.

   The *limit* argument sets the buffer limit for `StreamReader`
   wrappers for `asyncio.subprocess.Process.stdout` and `asyncio.subprocess.Process.stderr`
   (if `subprocess.PIPE` is passed to *stdout* and *stderr* arguments).

   Return a `asyncio.subprocess.Process` instance.

   See the documentation of `loop.subprocess_exec` for other
   parameters.

   If the process object is garbage collected while the process is still
   running, the child process will be killed.

   Changed in version 3.10
      Removed the *loop* parameter.

**`create_subprocess_shell(cmd, stdin=None, \`**

                 stdout=None, stderr=None, limit=65536, **kwds)

   Run the *cmd* shell command.

   The *limit* argument sets the buffer limit for `StreamReader`
   wrappers for `asyncio.subprocess.Process.stdout` and `asyncio.subprocess.Process.stderr`
   (if `subprocess.PIPE` is passed to *stdout* and *stderr* arguments).

   Return a `asyncio.subprocess.Process` instance.

   See the documentation of `loop.subprocess_shell` for other
   parameters.

   If the process object is garbage collected while the process is still
   running, the child process will be killed.

   **Important:**

      It is the application's responsibility to ensure that all whitespace and
      special characters are quoted appropriately to avoid [shell injection](https://en.wikipedia.org/wiki/Shell_injection#Shell_injection)
      vulnerabilities. The `shlex.quote` function can be used to properly
      escape whitespace and special shell characters in strings that are going
      to be used to construct shell commands.

   Changed in version 3.10
      Removed the *loop* parameter.

**Note:**

   Subprocesses are available for Windows if a `ProactorEventLoop` is
   used. See `Subprocess Support on Windows`
   for details.

**See also:**

   asyncio also has the following *low-level* APIs to work with subprocesses:
   `loop.subprocess_exec`, `loop.subprocess_shell`,
   `loop.connect_read_pipe`, `loop.connect_write_pipe`,
   as well as the `Subprocess Transports`
   and `Subprocess Protocols`.

---
Source: Python documentation, https://docs.python.org/3/library/asyncio-subprocess.html. Licence: PSF License 2, examples 0BSD.
