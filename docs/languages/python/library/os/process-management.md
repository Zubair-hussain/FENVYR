# os --- Miscellaneous operating system interfaces: Process Management

These functions may be used to create and manage processes.

The various `exec\*` functions take a list of arguments for the new
program loaded into the process.  In each case, the first of these arguments is
passed to the new program as its own name rather than as an argument a user may
have typed on a command line.  For the C programmer, this is the `argv[0]`
passed to a program's `main`.  For example, ``os.execv('/bin/echo',
['foo', 'bar'])` will only print `bar` on standard output; `foo`` will seem
to be ignored.

**`abort()`**

   Generate a `signal.SIGABRT` signal to the current process.  On Unix, the default
   behavior is to produce a core dump; on Windows, the process immediately returns
   an exit code of `3`.  Be aware that calling this function will not call the
   Python signal handler registered for `signal.SIGABRT` with
   `signal.signal`.

**`add_dll_directory(path)`**

   Add a path to the DLL search path.

   This search path is used when resolving dependencies for imported
   extension modules (the module itself is resolved through
   `sys.path`), and also by `ctypes`.

   Remove the directory by calling **close()** on the returned object
   or using it in a `with` statement.

   See the [Microsoft documentation](https://msdn.microsoft.com/44228cf2-6306-466c-8f16-f513cd3ba8b5)
   for more information about how DLLs are loaded.

   New in version 3.8
      Previous versions of CPython would resolve DLLs using the default
      behavior for the current process. This led to inconsistencies,
      such as only sometimes searching `PATH` or the current
      working directory, and OS functions such as `AddDllDirectory`
      having no effect.

      In 3.8, the two primary ways DLLs are loaded now explicitly
      override the process-wide behavior to ensure consistency. See the
      `porting notes` for information on
      updating libraries.

**`execl(path, arg0, arg1, ...)`**

              execle(path, arg0, arg1, ..., env)
              execlp(file, arg0, arg1, ...)
              execlpe(file, arg0, arg1, ..., env)
              execv(path, args)
              execve(path, args, env)
              execvp(file, args)
              execvpe(file, args, env)

   These functions all execute a new program, replacing the current process; they
   do not return.  On Unix, the new executable is loaded into the current process,
   and will have the same process id as the caller.  Errors will be reported as
   `OSError` exceptions.

   The current process is replaced immediately. Open file objects and
   descriptors are not flushed, so if there may be data buffered
   on these open files, you should flush them using
   `io.IOBase.flush` or `os.fsync` before calling an
   `exec\*` function.

   The "l" and "v" variants of the `exec\*` functions differ in how
   command-line arguments are passed.  The "l" variants are perhaps the easiest
   to work with if the number of parameters is fixed when the code is written; the
   individual parameters simply become additional parameters to the `execl\*`
   functions.  The "v" variants are good when the number of parameters is
   variable, with the arguments being passed in a list or tuple as the *args*
   parameter.  In either case, the arguments to the child process should start with
   the name of the command being run, but this is not enforced.

   The variants which include a "p" near the end (`execlp`,
   `execlpe`, `execvp`, and `execvpe`) will use the
   `PATH` environment variable to locate the program *file*.  When the
   environment is being replaced (using one of the `exec\*e` variants,
   discussed in the next paragraph), the new environment is used as the source of
   the `PATH` variable. The other variants, `execl`, `execle`,
   `execv`, and `execve`, will not use the `PATH` variable to
   locate the executable; *path* must contain an appropriate absolute or relative
   path. Relative paths must include at least one slash, even on Windows, as
   plain names will not be resolved.

   For `execle`, `execlpe`, `execve`, and `execvpe` (note
   that these all end in "e"), the *env* parameter must be a mapping which is
   used to define the environment variables for the new process (these are used
   instead of the current process' environment); the functions `execl`,
   `execlp`, `execv`, and `execvp` all cause the new process to
   inherit the environment of the current process.

   For `execve` on some platforms, *path* may also be specified as an open
   file descriptor.  This functionality may not be supported on your platform;
   you can check whether or not it is available using `os.supports_fd`.
   If it is unavailable, using it will raise a `NotImplementedError`.

   Changed in version 3.3
      Added support for specifying *path* as an open file descriptor
      for `execve`.

   Changed in version 3.6
      Accepts a `path-like object`.

**`_exit(n)`**

   Exit the process with status *n*, without calling cleanup handlers, flushing
   stdio buffers, etc.

   **Note:**

      The standard way to exit is `sys.exit(n)`.  `_exit` should
      normally only be used in the child process after a `fork`.

The following exit codes are defined and can be used with `_exit`,
although they are not required.  These are typically used for system programs
written in Python, such as a mail server's external command delivery program.

**Note:**

   Some of these may not be available on all Unix platforms, since there is some
   variation.  These constants are defined where they are defined by the underlying
   platform.

**`EX_OK`**

   Exit code that means no error occurred. May be taken from the defined value of
   `EXIT_SUCCESS` on some platforms. Generally has a value of zero.

**`EX_USAGE`**

   Exit code that means the command was used incorrectly, such as when the wrong
   number of arguments are given.

**`EX_DATAERR`**

   Exit code that means the input data was incorrect.

**`EX_NOINPUT`**

   Exit code that means an input file did not exist or was not readable.

**`EX_NOUSER`**

   Exit code that means a specified user did not exist.

**`EX_NOHOST`**

   Exit code that means a specified host did not exist.

**`EX_UNAVAILABLE`**

   Exit code that means that a required service is unavailable.

**`EX_SOFTWARE`**

   Exit code that means an internal software error was detected.

**`EX_OSERR`**

   Exit code that means an operating system error was detected, such as the
   inability to fork or create a pipe.

**`EX_OSFILE`**

   Exit code that means some system file did not exist, could not be opened, or had
   some other kind of error.

**`EX_CANTCREAT`**

   Exit code that means a user specified output file could not be created.

**`EX_IOERR`**

   Exit code that means that an error occurred while doing I/O on some file.

**`EX_TEMPFAIL`**

   Exit code that means a temporary failure occurred.  This indicates something
   that may not really be an error, such as a network connection that couldn't be
   made during a retryable operation.

**`EX_PROTOCOL`**

   Exit code that means that a protocol exchange was illegal, invalid, or not
   understood.

**`EX_NOPERM`**

   Exit code that means that there were insufficient permissions to perform the
   operation (but not intended for file system problems).

**`EX_CONFIG`**

   Exit code that means that some kind of configuration error occurred.

**`EX_NOTFOUND`**

   Exit code that means something like "an entry was not found".

**`fork()`**

   Fork a child process.  Return `0` in the child and the child's process id in the
   parent.  If an error occurs `OSError` is raised.

   Note that some platforms including FreeBSD <= 6.3 and Cygwin have
   known issues when using `fork()` from a thread.

   **Warning:**

      If you use TLS sockets in an application calling `fork()`, see
      the warning in the `ssl` documentation.

   **Warning:**

      On macOS the use of this function is unsafe when mixed with using
      higher-level system APIs, and that includes using `urllib.request`.

   Changed in version 3.8
      Calling `fork()` in a subinterpreter is no longer supported
      (`RuntimeError` is raised).

   Changed in version 3.12
      If Python is able to detect that your process has multiple
      threads, `os.fork` now raises a `DeprecationWarning`.

      We chose to surface this as a warning, when detectable, to better
      inform developers of a design problem that the POSIX platform
      specifically notes as not supported. Even in code that
      *appears* to work, it has never been safe to mix threading with
      `os.fork` on POSIX platforms. The CPython runtime itself has
      always made API calls that are not safe for use in the child
      process when threads existed in the parent (such as `malloc` and
      `free`).

      Users of macOS or users of libc or malloc implementations other
      than those typically found in glibc to date are among those
      already more likely to experience deadlocks running such code.

      See [this discussion on fork being incompatible with threads](https://discuss.python.org/t/33555)
      for technical details of why we're surfacing this longstanding
      platform compatibility problem to developers.

**`forkpty()`**

   Fork a child process, using a new pseudo-terminal as the child's controlling
   terminal. Return a pair of `(pid, fd)`, where *pid* is `0` in the child, the
   new child's process id in the parent, and *fd* is the file descriptor of the
   master end of the pseudo-terminal.  For a more portable approach, use the
   `pty` module.  If an error occurs `OSError` is raised.

   The returned file descriptor *fd* is `non-inheritable`.

   **Warning:**

      On macOS the use of this function is unsafe when mixed with using
      higher-level system APIs, and that includes using `urllib.request`.

   Changed in version 3.8
      Calling `forkpty()` in a subinterpreter is no longer supported
      (`RuntimeError` is raised).

   Changed in version 3.12
      If Python is able to detect that your process has multiple
      threads, this now raises a `DeprecationWarning`. See the
      longer explanation on `os.fork`.

   Changed in version 3.15
      The returned file descriptor is now made non-inheritable.

**`kill(pid, sig, /)`**

   Send signal *sig* to the process *pid*.  Constants for the specific signals
   available on the host platform are defined in the `signal` module.

   Windows: The `signal.CTRL_C_EVENT` and
   `signal.CTRL_BREAK_EVENT` signals are special signals which can
   only be sent to console processes which share a common console window,
   e.g., some subprocesses. Any other value for *sig* will cause the process
   to be unconditionally killed by the TerminateProcess API, and the exit code
   will be set to *sig*.

   See also `signal.pthread_kill`.

   Changed in version 3.2
      Added Windows support.

**`killpg(pgid, sig, /)`**

   Send the signal *sig* to the process group *pgid*.

**`nice(increment, /)`**

   Add *increment* to the process's "niceness".  Return the new niceness.

**`pidfd_open(pid, flags=0)`**

   Return a file descriptor referring to the process *pid* with *flags* set.
   This descriptor can be used to perform process management without races
   and signals.

   See the `pidfd_open(2)` man page for more details.

   New in version 3.9

   **`PIDFD_NONBLOCK`**

      This flag indicates that the file descriptor will be non-blocking.
      If the process referred to by the file descriptor has not yet terminated,
      then an attempt to wait on the file descriptor using `waitid(2)`
      will immediately return the error `errno.EAGAIN` rather than blocking.

   New in version 3.12

**`pidfd_getfd(pidfd, targetfd, *, flags=0)`**

   Duplicate *targetfd* from the process referred to by the process file
   descriptor *pidfd*, into the calling process.  The returned file descriptor
   is `non-inheritable`.

   *flags* is reserved, and currently must be `0`.

   See the `pidfd_getfd(2)` man page for more details.

   New in version 3.16

**`plock(op, /)`**

   Lock program segments into memory.  The value of *op* (defined in
   `<sys/lock.h>`) determines which segments are locked.

**`popen(cmd, mode='r', buffering=-1)`**

   Open a pipe to or from command *cmd*.
   The return value is an open file object
   connected to the pipe, which can be read or written depending on whether *mode*
   is `'r'` (default) or `'w'`.
   The *buffering* argument have the same meaning as
   the corresponding argument to the built-in `open` function. The
   returned file object reads or writes text strings rather than bytes.

   The `close` method returns `None` if the subprocess exited
   successfully, or the subprocess's return code if there was an
   error. On POSIX systems, if the return code is positive it
   represents the return value of the process left-shifted by one
   byte.  If the return code is negative, the process was terminated
   by the signal given by the negated value of the return code.  (For
   example, the return value might be `- signal.SIGKILL` if the
   subprocess was killed.)  On Windows systems, the return value
   contains the signed integer return code from the child process.

   On Unix, `waitstatus_to_exitcode` can be used to convert the `close`
   method result (exit status) into an exit code if it is not `None`. On
   Windows, the `close` method result is directly the exit code
   (or `None`).

   This is implemented using `subprocess.Popen`; see that class's
   documentation for more powerful ways to manage and communicate with
   subprocesses.

   **Note:**
      The `Python UTF-8 Mode` affects encodings used
      for *cmd* and pipe contents.

      `popen` is a simple wrapper around `subprocess.Popen`.
      Use `subprocess.Popen` or `subprocess.run` to
      control options like encodings.

      The `subprocess` module is recommended instead.

**`posix_spawn(path, argv, env, *, file_actions=None, \`**

                          setpgroup=None, resetids=False, setsid=False, setsigmask=(), \
                          setsigdef=(), scheduler=None)

   Wraps the `posix_spawn` C library API for use from Python.

   Most users should use `subprocess.run` instead of `posix_spawn`.

   The positional-only arguments *path*, *args*, and *env* are similar to
   `execve`. *env* is allowed to be `None`, in which case current
   process' environment is used.

   The *path* parameter is the path to the executable file.  The *path* should
   contain a directory.  Use `posix_spawnp` to pass an executable file
   without directory.

   The *file_actions* argument may be a sequence of tuples describing actions
   to take on specific file descriptors in the child process between the C
   library implementation's `fork` and `exec` steps.
   The first item in each tuple must be one of the three type indicator
   listed below describing the remaining tuple elements:

   **`POSIX_SPAWN_OPEN`**

      (`os.POSIX_SPAWN_OPEN`, *fd*, *path*, *flags*, *mode*)

      Performs `os.dup2(os.open(path, flags, mode), fd)`.

   **`POSIX_SPAWN_CLOSE`**

      (`os.POSIX_SPAWN_CLOSE`, *fd*)

      Performs `os.close(fd)`.

   **`POSIX_SPAWN_DUP2`**

      (`os.POSIX_SPAWN_DUP2`, *fd*, *new_fd*)

      Performs `os.dup2(fd, new_fd)`.

   **`POSIX_SPAWN_CLOSEFROM`**

      (`os.POSIX_SPAWN_CLOSEFROM`, *fd*)

      Performs `os.closerange(fd, INF)`.

   These tuples correspond to the C library
   `posix_spawn_file_actions_addopen`,
   `posix_spawn_file_actions_addclose`,
   `posix_spawn_file_actions_adddup2`, and
   `posix_spawn_file_actions_addclosefrom_np` API calls used to prepare
   for the `posix_spawn` call itself.

   The *setpgroup* argument will set the process group of the child to the value
   specified. If the value specified is 0, the child's process group ID will be
   made the same as its process ID. If the value of *setpgroup* is not set, the
   child will inherit the parent's process group ID. This argument corresponds
   to the C library `POSIX_SPAWN_SETPGROUP` flag.

   If the *resetids* argument is `True` it will reset the effective UID and
   GID of the child to the real UID and GID of the parent process. If the
   argument is `False`, then the child retains the effective UID and GID of
   the parent. In either case, if the set-user-ID and set-group-ID permission
   bits are enabled on the executable file, their effect will override the
   setting of the effective UID and GID. This argument corresponds to the C
   library `POSIX_SPAWN_RESETIDS` flag.

   If the *setsid* argument is `True`, it will create a new session ID
   for `posix_spawn`. *setsid* requires `POSIX_SPAWN_SETSID`
   or `POSIX_SPAWN_SETSID_NP` flag. Otherwise, `NotImplementedError`
   is raised.

   The *setsigmask* argument will set the signal mask to the signal set
   specified. If the parameter is not used, then the child inherits the
   parent's signal mask. This argument corresponds to the C library
   `POSIX_SPAWN_SETSIGMASK` flag.

   The *setsigdef* argument will reset the disposition of all signals in the set
   specified. This argument corresponds to the C library
   `POSIX_SPAWN_SETSIGDEF` flag.

   The *scheduler* argument must be a tuple containing the (optional) scheduler
   policy and an instance of `sched_param` with the scheduler parameters.
   A value of `None` in the place of the scheduler policy indicates that is
   not being provided. This argument is a combination of the C library
   `POSIX_SPAWN_SETSCHEDPARAM` and `POSIX_SPAWN_SETSCHEDULER`
   flags.

   New in version 3.8

   Changed in version 3.13
      *env* parameter accepts `None`.
      `os.POSIX_SPAWN_CLOSEFROM` is available on platforms where
      `posix_spawn_file_actions_addclosefrom_np` exists.

**`posix_spawnp(path, argv, env, *, file_actions=None, \`**

                          setpgroup=None, resetids=False, setsid=False, setsigmask=(), \
                          setsigdef=(), scheduler=None)

   Wraps the `posix_spawnp` C library API for use from Python.

   Similar to `posix_spawn` except that the system searches
   for the *executable* file in the list of directories specified by the
   `PATH` environment variable (in the same way as for `execvp(3)`).

   New in version 3.8

**`register_at_fork(*, before=None, after_in_parent=None, \`**

                               after_in_child=None)

   Register callables to be executed when a new child process is forked
   using `os.fork` or similar process cloning APIs.
   The parameters are optional and keyword-only.
   Each specifies a different call point.

   * *before* is a function called before forking a child process.
   * *after_in_parent* is a function called from the parent process
     after forking a child process.
   * *after_in_child* is a function called from the child process.

   These calls are only made if control is expected to return to the
   Python interpreter.  A typical `subprocess` launch will not
   trigger them as the child is not going to re-enter the interpreter.

   Functions registered for execution before forking are called in
   reverse registration order.  Functions registered for execution
   after forking (either in the parent or in the child) are called
   in registration order.

   Note that `fork` calls made by third-party C code may not
   call those functions, unless it explicitly calls `PyOS_BeforeFork`,
   `PyOS_AfterFork_Parent` and `PyOS_AfterFork_Child`.

   There is no way to unregister a function.

   New in version 3.7

**`spawnl(mode, file, ...)`**

              spawnle(mode, file, ..., env)
              spawnlp(mode, file, ...)
              spawnlpe(mode, file, ..., env)
              spawnv(mode, file, args)
              spawnve(mode, file, args, env)
              spawnvp(mode, file, args)
              spawnvpe(mode, file, args, env)

   Execute the program *file* in a new process.

   (Note that the `subprocess` module provides more powerful facilities for
   spawning new processes and retrieving their results; using that module is
   preferable to using these functions.  Check especially the
   `subprocess-replacements` section.)

   If *mode* is `P_NOWAIT`, this function returns the process id of the new
   process; if *mode* is `P_WAIT`, returns the process's exit code if it
   exits normally, or `-signal`, where *signal* is the signal that killed the
   process.  On Windows, the process id will actually be the process handle, so can
   be used with the `waitpid` function.

   Note on VxWorks, this function doesn't return `-signal` when the new process is
   killed. Instead it raises OSError exception.

   The "l" and "v" variants of the `spawn\*` functions differ in how
   command-line arguments are passed.  The "l" variants are perhaps the easiest
   to work with if the number of parameters is fixed when the code is written; the
   individual parameters simply become additional parameters to the
   `spawnl\*` functions.  The "v" variants are good when the number of
   parameters is variable, with the arguments being passed in a list or tuple as
   the *args* parameter.  In either case, the arguments to the child process must
   start with the name of the command being run.

   The variants which include a second "p" near the end (`spawnlp`,
   `spawnlpe`, `spawnvp`, and `spawnvpe`) will use the
   `PATH` environment variable to locate the program *file*.  When the
   environment is being replaced (using one of the `spawn\*e` variants,
   discussed in the next paragraph), the new environment is used as the source of
   the `PATH` variable.  The other variants, `spawnl`,
   `spawnle`, `spawnv`, and `spawnve`, will not use the
   `PATH` variable to locate the executable; *file* must contain an
   appropriate absolute or relative path.

   For `spawnle`, `spawnlpe`, `spawnve`, and `spawnvpe`
   (note that these all end in "e"), the *env* parameter must be a mapping
   which is used to define the environment variables for the new process (they are
   used instead of the current process' environment); the functions
   `spawnl`, `spawnlp`, `spawnv`, and `spawnvp` all cause
   the new process to inherit the environment of the current process.  Note that
   keys and values in the *env* dictionary must be strings; invalid keys or
   values will cause the function to fail, with a return value of `127`.

   As an example, the following calls to `spawnlp` and `spawnvpe` are
   equivalent:

```python
import os
os.spawnlp(os.P_WAIT, 'cp', 'cp', 'index.html', '/dev/null')

L = ['cp', 'index.html', '/dev/null']
os.spawnvpe(os.P_WAIT, 'cp', L, os.environ)
```

   Changed in version 3.6
      Accepts a `path-like object`.

      The `subprocess` module is recommended instead.

**`P_NOWAIT`**

          P_NOWAITO

   Possible values for the *mode* parameter to the `spawn\*` family of
   functions.  If either of these values is given, the `spawn\*` functions
   will return as soon as the new process has been created, with the process id as
   the return value.

**`P_WAIT`**

   Possible value for the *mode* parameter to the `spawn\*` family of
   functions.  If this is given as *mode*, the `spawn\*` functions will not
   return until the new process has run to completion and will return the exit code
   of the process the run is successful, or `-signal` if a signal kills the
   process.

**`P_DETACH`**

          P_OVERLAY

   Possible values for the *mode* parameter to the `spawn\*` family of
   functions.  These are less portable than those listed above. `P_DETACH`
   is similar to `P_NOWAIT`, but the new process is detached from the
   console of the calling process. If `P_OVERLAY` is used, the current
   process will be replaced; the `spawn\*` function will not return.

**`startfile(path, [operation], [arguments], [cwd], [show_cmd])`**

   Start a file with its associated application.

   When *operation* is not specified, this acts like double-clicking
   the file in Windows Explorer, or giving the file name as an argument to the
   `start` command from the interactive command shell: the file is opened
   with whatever application (if any) its extension is associated.

   When another *operation* is given, it must be a "command verb" that specifies
   what should be done with the file. Common verbs documented by Microsoft are `'open'`,
   `'print'` and  `'edit'` (to be used on files) as well as `'explore'` and
   `'find'` (to be used on directories).

   When launching an application, specify *arguments* to be passed as a single
   string. This argument may have no effect when using this function to launch a
   document.

   The default working directory is inherited, but may be overridden by the *cwd*
   argument. This should be an absolute path. A relative *path* will be resolved
   against this argument.

   Use *show_cmd* to override the default window style. Whether this has any
   effect will depend on the application being launched. Values are integers as
   supported by the Win32 `ShellExecute` function.

   `startfile` returns as soon as the associated application is launched.
   There is no option to wait for the application to close, and no way to retrieve
   the application's exit status.  The *path* parameter is relative to the current
   directory or *cwd*.  If you want to use an absolute path, make sure the first
   character is not a slash (`'/'`)  Use `pathlib` or the
   `os.path.normpath` function to ensure that paths are properly encoded for
   Win32.

   To reduce interpreter startup overhead, the Win32 `ShellExecute`
   function is not resolved until this function is first called.  If the function
   cannot be resolved, `NotImplementedError` will be raised.

   Changed in version 3.10
      Added the *arguments*, *cwd* and *show_cmd* arguments, and the
      `os.startfile/2` audit event.

**`system(command)`**

   Execute the command (a string) in a subshell.  This is implemented by calling
   the Standard C function `system`, and has the same limitations.
   Changes to `sys.stdin`, etc. are not reflected in the environment of
   the executed command. If *command* generates any output, it will be sent to
   the interpreter standard output stream. The C standard does not
   specify the meaning of the return value of the C function, so the return
   value of the Python function is system-dependent.

   On Unix, the return value is the exit status of the process encoded in the
   format specified for `wait`.

   On Windows, the return value is that returned by the system shell after
   running *command*.  The shell is given by the Windows environment variable
   `COMSPEC`: it is usually `cmd.exe`, which returns the exit
   status of the command run; on systems using a non-native shell, consult your
   shell documentation.

   The executed command inherits file descriptors according to their
   inheritable flag, as described in `fd_inheritance`.

   The `subprocess` module provides more powerful facilities for spawning
   new processes and retrieving their results; using that module is recommended
   to using this function.  See the `subprocess-replacements` section in
   the `subprocess` documentation for some helpful recipes.

   On Unix, `waitstatus_to_exitcode` can be used to convert the result
   (exit status) into an exit code. On Windows, the result is directly the exit
   code.

**`times()`**

   Returns the current global process times.
   The return value is an object with five attributes:

   * `user` - user time
   * `system` - system time
   * `children_user` - user time of all child processes
   * `children_system` - system time of all child processes
   * `elapsed` - elapsed real time since a fixed point in the past

   For backwards compatibility, this object also behaves like a five-tuple
   containing `user`, `system`, `children_user`,
   `children_system`, and `elapsed` in that order.

   See the Unix manual page
   `times(2)` and [times(3)](https://man.freebsd.org/cgi/man.cgi?time(3)) manual page on Unix or [the GetProcessTimes MSDN](https://docs.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes)
   on Windows. On Windows, only `user` and `system` are known; the other attributes are zero.

   Changed in version 3.3
      Return type changed from a tuple to a tuple-like object
      with named attributes.

**`wait()`**

   Wait for completion of a child process, and return a tuple containing its pid
   and exit status indication: a 16-bit number, whose low byte is the signal number
   that killed the process, and whose high byte is the exit status (if the signal
   number is zero); the high bit of the low byte is set if a core file was
   produced.

   If there are no children that could be waited for, `ChildProcessError`
   is raised.

   `waitstatus_to_exitcode` can be used to convert the exit status into an
   exit code.

   **See also:**

      The other `wait*` functions documented below can be used to wait for the
      completion of a specific child process and have more options.
      `waitpid` is the only one also available on Windows.

**`waitid(idtype, id, options, /)`**

   Wait for the completion of a child process.

   *idtype* can be `P_PID`, `P_PGID`, `P_ALL`, or (on Linux) `P_PIDFD`.
   The interpretation of *id* depends on it; see their individual descriptions.

   *options* is an OR combination of flags.  At least one of `WEXITED`,
   `WSTOPPED` or `WCONTINUED` is required;
   `WNOHANG` and `WNOWAIT` are additional optional flags.

   The return value is an object representing the data contained in the
   `siginfo_t` structure with the following attributes:

   * `si_pid` (process ID)
   * `si_uid` (real user ID of the child)
   * `si_signo` (always `signal.SIGCHLD`)
   * `si_status` (the exit status or signal number, depending on `si_code`)
   * `si_code` (see `CLD_EXITED` for possible values)

   If `WNOHANG` is specified and there are no matching children in the
   requested state, `None` is returned.
   Otherwise, if there are no matching children
   that could be waited for, `ChildProcessError` is raised.

   New in version 3.3

   Changed in version 3.13
      This function is now available on macOS as well.

**`waitpid(pid, options, /)`**

   The details of this function differ on Unix and Windows.

   On Unix: Wait for completion of a child process given by process id *pid*, and
   return a tuple containing its process id and exit status indication (encoded as
   for `wait`).  The semantics of the call are affected by the value of the
   integer *options*, which should be `0` for normal operation.

   If *pid* is greater than `0`, `waitpid` requests status information for
   that specific process.  If *pid* is `0`, the request is for the status of any
   child in the process group of the current process.  If *pid* is `-1`, the
   request pertains to any child of the current process.  If *pid* is less than
   `-1`, status is requested for any process in the process group `-pid` (the
   absolute value of *pid*).

   *options* is an OR combination of flags.  If it contains `WNOHANG` and
   there are no matching children in the requested state, `(0, 0)` is
   returned.  Otherwise, if there are no matching children that could be waited
   for, `ChildProcessError` is raised.  Other options that can be used are
   `WUNTRACED` and `WCONTINUED`.

   On Windows: Wait for completion of a process given by process handle *pid*, and
   return a tuple containing *pid*, and its exit status shifted left by 8 bits
   (shifting makes cross-platform use of the function easier). A *pid* less than or
   equal to `0` has no special meaning on Windows, and raises an exception. The
   value of integer *options* has no effect. *pid* can refer to any process whose
   id is known, not necessarily a child process. The `spawn\*`
   functions called with `P_NOWAIT` return suitable process handles.

   `waitstatus_to_exitcode` can be used to convert the exit status into an
   exit code.

   Changed in version 3.5
      If the system call is interrupted and the signal handler does not raise an
      exception, the function now retries the system call instead of raising an
      `InterruptedError` exception (see `475` for the rationale).

**`wait3(options)`**

   Similar to `waitpid`, except no process id argument is given and a
   3-element tuple containing the child's process id, exit status indication,
   and resource usage information is returned.  Refer to
   `resource.getrusage` for details on resource usage information.  The
   *options* argument is the same as that provided to `waitpid` and
   `wait4`.

   `waitstatus_to_exitcode` can be used to convert the exit status into an
   exitcode.

**`wait4(pid, options)`**

   Similar to `waitpid`, except a 3-element tuple, containing the child's
   process id, exit status indication, and resource usage information is
   returned.  Refer to `resource.getrusage` for details on resource usage
   information.  The arguments to `wait4` are the same as those provided
   to `waitpid`.

   `waitstatus_to_exitcode` can be used to convert the exit status into an
   exitcode.

**`P_PID`**

          P_PGID
          P_ALL
          P_PIDFD

   These are the possible values for *idtype* in `waitid`. They affect
   how *id* is interpreted:

   * `P_PID` - wait for the child whose PID is *id*.
   * `P_PGID` - wait for any child whose progress group ID is *id*.
   * `P_ALL` - wait for any child; *id* is ignored.
   * `P_PIDFD` - wait for the child identified by the file descriptor
     *id* (a process file descriptor created with `pidfd_open`).

   **Note:** `P_PIDFD` is only available on Linux >= 5.4.

   New in version 3.3
   New in version 3.9
      The `P_PIDFD` constant.

**`WCONTINUED`**

   This *options* flag for `waitpid`, `wait3`, `wait4`, and
   `waitid` causes child processes to be reported if they have been
   continued from a job control stop since they were last reported.

**`WEXITED`**

   This *options* flag for `waitid` causes child processes that have terminated to
   be reported.

   The other `wait*` functions always report children that have terminated,
   so this option is not available for them.

   New in version 3.3

**`WSTOPPED`**

   This *options* flag for `waitid` causes child processes that have been stopped
   by the delivery of a signal to be reported.

   This option is not available for the other `wait*` functions.

   New in version 3.3

**`WUNTRACED`**

   This *options* flag for `waitpid`, `wait3`, and `wait4` causes
   child processes to also be reported if they have been stopped but their
   current state has not been reported since they were stopped.

   This option is not available for `waitid`.

**`WNOHANG`**

   This *options* flag causes `waitpid`, `wait3`, `wait4`, and
   `waitid` to return right away if no child process status is available
   immediately.

**`WNOWAIT`**

   This *options* flag causes `waitid` to leave the child in a waitable state, so that
   a later `wait*` call can be used to retrieve the child status information again.

   This option is not available for the other `wait*` functions.

**`CLD_EXITED`**

          CLD_KILLED
          CLD_DUMPED
          CLD_TRAPPED
          CLD_STOPPED
          CLD_CONTINUED

   These are the possible values for `si_code` in the result returned by
   `waitid`.

   New in version 3.3

   Changed in version 3.9
      Added `CLD_KILLED` and `CLD_STOPPED` values.

**`waitstatus_to_exitcode(status)`**

   Convert a wait status to an exit code.

   On Unix:

   * If the process exited normally (if `WIFEXITED(status)` is true),
     return the process exit status (return `WEXITSTATUS(status)`):
     result greater than or equal to 0.
   * If the process was terminated by a signal (if `WIFSIGNALED(status)` is
     true), return `-signum` where *signum* is the number of the signal that
     caused the process to terminate (return `-WTERMSIG(status)`):
     result less than 0.
   * Otherwise, raise a `ValueError`.

   On Windows, return *status* shifted right by 8 bits.

   On Unix, if the process is being traced or if `waitpid` was called
   with `WUNTRACED` option, the caller must first check if
   `WIFSTOPPED(status)` is true. This function must not be called if
   `WIFSTOPPED(status)` is true.

   **See also:**

      `WIFEXITED`, `WEXITSTATUS`, `WIFSIGNALED`,
      `WTERMSIG`, `WIFSTOPPED`, `WSTOPSIG` functions.

   New in version 3.9

The following functions take a process status code as returned by
`system`, `wait`, or `waitpid` as a parameter.  They may be
used to determine the disposition of a process.

**`WCOREDUMP(status, /)`**

   Return `True` if a core dump was generated for the process, otherwise
   return `False`.

   This function should be employed only if `WIFSIGNALED` is true.

**`WIFCONTINUED(status)`**

   Return `True` if a stopped child has been resumed by delivery of
   `signal.SIGCONT` (if the process has been continued from a job
   control stop), otherwise return `False`.

   See `WCONTINUED` option.

**`WIFSTOPPED(status)`**

   Return `True` if the process was stopped by delivery of a signal,
   otherwise return `False`.

   `WIFSTOPPED` only returns `True` if the `waitpid` call was
   done using `WUNTRACED` option or when the process is being traced (see
   `ptrace(2)`).

**`WIFSIGNALED(status)`**

   Return `True` if the process was terminated by a signal, otherwise return
   `False`.

**`WIFEXITED(status)`**

   Return `True` if the process exited terminated normally, that is,
   by calling `exit()` or `_exit()`, or by returning from `main()`;
   otherwise return `False`.

**`WEXITSTATUS(status)`**

   Return the process exit status.

   This function should be employed only if `WIFEXITED` is true.

**`WSTOPSIG(status)`**

   Return the signal which caused the process to stop.

   This function should be employed only if `WIFSTOPPED` is true.

**`WTERMSIG(status)`**

   Return the number of the signal that caused the process to terminate.

   This function should be employed only if `WIFSIGNALED` is true.

---
Source: Python documentation, https://docs.python.org/3/library/os.html. Licence: PSF License 2, examples 0BSD.
