# subprocess --- Subprocess management: Popen Objects

Instances of the `Popen` class have the following methods:

**`Popen.poll()`**

   Check if child process has terminated.  Set and return
   `Popen.returncode` attribute. Otherwise, returns `None`.

**`Popen.wait(timeout=None)`**

   Wait for child process to terminate.  Set and return
   `Popen.returncode` attribute.

   If the process does not terminate after *timeout* seconds, raise a
   `TimeoutExpired` exception.  It is safe to catch this exception and
   retry the wait.

   **Note:**

      This will deadlock when using `stdout=PIPE` or `stderr=PIPE`
      and the child process generates enough output to a pipe such that
      it blocks waiting for the OS pipe buffer to accept more data.
      Use `Popen.communicate` when using pipes to avoid that.

   **Note:**

      When `timeout` is not `None` and the platform supports it, an
      efficient event-driven mechanism is used to wait for process termination:

      - Linux >= 5.3 uses `os.pidfd_open` + `select.poll`
      - macOS and other BSD variants use `select.kqueue` +
        `KQ_FILTER_PROC` + `KQ_NOTE_EXIT`
      - Windows uses `WaitForSingleObject`

      If none of these mechanisms are available, the function falls back to a
      busy loop (non-blocking call and short sleeps).

   **Note:**

      Use the `asyncio` module for an asynchronous wait: see
      `asyncio.create_subprocess_exec`.

   **Note:**

      On POSIX, if the exit status of the child process
      has already been collected by other code
      (for example, by `os.wait` or `os.waitpid`,
      or because `signal.SIGCHLD` is ignored),
      it is lost and `Popen.returncode` is set to `0`.

   Changed in version 3.3
      *timeout* was added.

   Changed in version 3.15
      if *timeout* is not `None`, use efficient event-driven implementation
      on Linux >= 5.3 and macOS / BSD.

**`Popen.communicate(input=None, timeout=None)`**

   Interact with process: Send data to stdin.  Read data from stdout and stderr,
   until end-of-file is reached.  Wait for process to terminate and set the
   `Popen.returncode` attribute.  The optional *input* argument should be
   data to be sent to the child process, or `None`, if no data should be sent
   to the child.  If streams were opened in text mode, *input* must be a string.
   Otherwise, it must be bytes.

   `communicate` returns a tuple `(stdout_data, stderr_data)`.
   The data will be strings if streams were opened in text mode; otherwise,
   bytes.

   Note that if you want to send data to the process's stdin, you need to create
   the Popen object with `stdin=PIPE`.  Similarly, to get anything other than
   `None` in the result tuple, you need to give `stdout=PIPE` and/or
   `stderr=PIPE` too.

   If the process does not terminate after *timeout* seconds, a
   `TimeoutExpired` exception will be raised.  Catching this exception and
   retrying communication will not lose any output.  Supplying *input* to a
   subsequent post-timeout `communicate` call is in undefined behavior
   and may become an error in the future.

   The child process is not killed if the timeout expires, so in order to
   cleanup properly a well-behaved application should kill the child process and
   finish communication:

```python
proc = subprocess.Popen(...)
try:
    outs, errs = proc.communicate(timeout=15)
except TimeoutExpired:
    proc.kill()
    outs, errs = proc.communicate()
```

   After a call to `Popen.communicate` raises `TimeoutExpired`, do
   not call `Popen.wait`. Use an additional `Popen.communicate`
   call to finish handling pipes and populate the `Popen.returncode`
   attribute.

   **Note:**

      The data read is buffered in memory, so do not use this method if the data
      size is large or unlimited.

   Changed in version 3.3
      *timeout* was added.

**`Popen.send_signal(signal)`**

   Sends the signal *signal* to the child.

   Do nothing if the process completed.

   **Note:**

      On Windows, SIGTERM is an alias for `terminate`. CTRL_C_EVENT and
      CTRL_BREAK_EVENT can be sent to processes started with a *creationflags*
      parameter which includes `CREATE_NEW_PROCESS_GROUP`.
      But a new process group ignores CTRL_C_EVENT,
      unless the process re-enables it with the Win32 function
      `SetConsoleCtrlHandler`,
      so CTRL_BREAK_EVENT is more reliable.

**`Popen.terminate()`**

   Stop the child. On POSIX OSs the method sends `signal.SIGTERM` to the
   child. On Windows the Win32 API function `TerminateProcess` is called
   to stop the child.

**`Popen.kill()`**

   Kills the child. On POSIX OSs the function sends SIGKILL to the child.
   On Windows `kill` is an alias for `terminate`.

The following attributes are also set by the class for you to access.
Reassigning them to new values is unsupported:

**`Popen.args`**

   The *args* argument as it was passed to `Popen` -- a
   sequence of program arguments or else a single string.

   New in version 3.3

**`Popen.stdin`**

   If the *stdin* argument was `PIPE`, this attribute is a writeable
   stream object as returned by `open`. If the *encoding* or *errors*
   arguments were specified or the *text* or *universal_newlines* argument
   was `True`, the stream is a text stream, otherwise it is a byte stream.
   If the *stdin* argument was not `PIPE`, this attribute is `None`.

**`Popen.stdout`**

   If the *stdout* argument was `PIPE`, this attribute is a readable
   stream object as returned by `open`. Reading from the stream provides
   output from the child process. If the *encoding* or *errors* arguments were
   specified or the *text* or *universal_newlines* argument was `True`, the
   stream is a text stream, otherwise it is a byte stream. If the *stdout*
   argument was not `PIPE`, this attribute is `None`.

**`Popen.stderr`**

   If the *stderr* argument was `PIPE`, this attribute is a readable
   stream object as returned by `open`. Reading from the stream provides
   error output from the child process. If the *encoding* or *errors* arguments
   were specified or the *text* or *universal_newlines* argument was `True`, the
   stream is a text stream, otherwise it is a byte stream. If the *stderr* argument
   was not `PIPE`, this attribute is `None`.

**Warning:**

   Use `Popen.communicate` rather than `.stdin.write`,
   `.stdout.read` or `.stderr.read` to avoid
   deadlocks due to any of the other OS pipe buffers filling up and blocking the
   child process.

**`Popen.pid`**

   The process ID of the child process.

   Note that if you set the *shell* argument to `True`, this is the process ID
   of the spawned shell.

**`Popen.returncode`**

   The child return code. Initially `None`, `returncode` is set by
   a call to the `poll`, `wait`, or `communicate` methods
   if they detect that the process has terminated.

   A `None` value indicates that the process hadn't yet terminated at the
   time of the last method call.

   A negative value `-N` indicates that the child was terminated by signal
   `N` (POSIX only).

   When `shell=True`, the return code reflects the exit status of the shell
   itself (e.g. `/bin/sh`), which may map signals to codes such as
   `128+N`. See the documentation of the shell (for example, the Bash
   manual's Exit Status) for details.

---
Source: Python documentation, https://docs.python.org/3/library/subprocess.html. Licence: PSF License 2, examples 0BSD.
