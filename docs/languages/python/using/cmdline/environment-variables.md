# Command line and environment: Environment variables

These environment variables influence Python's behavior, they are processed
before the command-line switches other than -E or -I.  It is customary that
command-line switches override environmental variables where there is a
conflict.

**`PYTHONHOME`**

   Change the location of the standard Python libraries.  By default, the
   libraries are searched in `{prefix}/lib/python{version}` and
   `{exec_prefix}/lib/python{version}`, where `{prefix}` and
   `{exec_prefix}` are installation-dependent directories, both defaulting
   to `/usr/local`.

   When `PYTHONHOME` is set to a single directory, its value replaces
   both `{prefix}` and `{exec_prefix}`.  To specify different values
   for these, set `PYTHONHOME` to `{prefix}:{exec_prefix}`.

**`PYTHONPATH`**

   Augment the default search path for module files.  The format is the same as
   the shell's `PATH`: one or more directory pathnames separated by
   `os.pathsep` (e.g. colons on Unix or semicolons on Windows).
   Non-existent directories are silently ignored.

   In addition to normal directories, individual `PYTHONPATH` entries
   may refer to zipfiles containing pure Python modules (in either source or
   compiled form). Extension modules cannot be imported from zipfiles.

   The default search path is installation dependent, but generally begins with
   `{prefix}/lib/python{version}` (see `PYTHONHOME` above).  It
   is *always* appended to `PYTHONPATH`.

   An additional directory will be inserted in the search path in front of
   `PYTHONPATH` as described above under
   `using-on-interface-options`. The search path can be manipulated from
   within a Python program as the variable `sys.path`.

**`PYTHONSAFEPATH`**

   If this is set to a non-empty string, don't prepend a potentially unsafe
   path `sys._path0` to `sys.path`.

   See also the `-P` option.

   New in version 3.11

**`PYTHONPLATLIBDIR`**

   If this is set to a non-empty string, it overrides the `sys.platlibdir`
   value.

   New in version 3.9

**`PYTHONSTARTUP`**

   If this is the name of a readable file, the Python commands in that file are
   executed before the first prompt is displayed in interactive mode.  The file
   is executed in the same namespace where interactive commands are executed so
   that objects defined or imported in it can be used without qualification in
   the interactive session.  You can also change the prompts `sys.ps1` and
   `sys.ps2` and the hook `sys.__interactivehook__` in this file.

**`PYTHONOPTIMIZE`**

   If this is set to a non-empty string it is equivalent to specifying the

**`PYTHONBREAKPOINT`**

   If this is set, it names a callable using dotted-path notation.  The module
   containing the callable will be imported and then the callable will be run
   by the default implementation of `sys.breakpointhook` which itself is
   called by built-in `breakpoint`.  If not set, or set to the empty
   string, it is equivalent to the value "pdb.set_trace".  Setting this to the
   string "0" causes the default implementation of `sys.breakpointhook`
   to do nothing but return immediately.

   New in version 3.7

**`PYTHONDEBUG`**

   If this is set to a non-empty string it is equivalent to specifying the

   This environment variable requires a `debug build of Python`, otherwise it's ignored.

**`PYTHONINSPECT`**

   If this is set to a non-empty string it is equivalent to specifying the

   This variable can also be modified by Python code using `os.environ`
   to force inspect mode on program termination.

   Changed in version 3.12.5 (also 3.11.10, 3.10.15, 3.9.20, and 3.8.20)
      Emits audit events.

   Changed in version 3.13
      Uses PyREPL if possible, in which case `PYTHONSTARTUP` is
      also executed. Emits audit events.

**`PYTHONUNBUFFERED`**

   If this is set to a non-empty string it is equivalent to specifying the

**`PYTHONVERBOSE`**

   If this is set to a non-empty string it is equivalent to specifying the

**`PYTHONCASEOK`**

   If this is set, Python ignores case in `import` statements.  This
   only works on Windows and macOS.

**`PYTHONDONTWRITEBYTECODE`**

   If this is set to a non-empty string, Python won't try to write `.pyc`
   files on the import of source modules.  This is equivalent to
   specifying the `-B` option.

**`PYTHONPYCACHEPREFIX`**

   If this is set, Python will write `.pyc` files in a mirror directory tree
   at this path, instead of in `__pycache__` directories within the source
   tree. This is equivalent to specifying the `-X`
   `pycache_prefix=PATH` option.

   New in version 3.8

**`PYTHONHASHSEED`**

   If this variable is not set or set to `random`, a random value is used
   to seed the hashes of str and bytes objects.

   If `PYTHONHASHSEED` is set to an integer value, it is used as a fixed
   seed for generating the hash() of the types covered by the hash
   randomization.

   Its purpose is to allow repeatable hashing, such as for selftests for the
   interpreter itself, or to allow a cluster of python processes to share hash
   values.

   The integer must be a decimal number in the range [0,4294967295].  Specifying
   the value 0 will disable hash randomization.

   New in version 3.2.3

**`PYTHONINTMAXSTRDIGITS`**

   If this variable is set to an integer, it is used to configure the
   interpreter's global `integer string conversion length limitation`.

   New in version 3.11

**`PYTHONIOENCODING`**

   If this is set before running the interpreter, it overrides the encoding used
   for stdin/stdout/stderr, in the syntax `encodingname:errorhandler`.  Both
   the `encodingname` and the `:errorhandler` parts are optional and have
   the same meaning as in `str.encode`.

   For stderr, the `:errorhandler` part is ignored; the handler will always be
   `'backslashreplace'`.

   Changed in version 3.4
      The `encodingname` part is now optional.

   Changed in version 3.6
      On Windows, the encoding specified by this variable is ignored for interactive
      console buffers unless `PYTHONLEGACYWINDOWSSTDIO` is also specified.
      Files and pipes redirected through the standard streams are not affected.

**`PYTHONNOUSERSITE`**

   This is equivalent to the `-s` option.  If this is set, Python won't
   add the `user site-packages directory` to
   `sys.path`.

   **See also:**

      `370` -- Per user site-packages directory

**`PYTHONUSERBASE`**

   Defines the `user base directory`, which is used to
   compute the path of the `user site-packages directory`
   and `installation paths` for
   `python -m pip install --user`.

   To disable the user site-packages, see `PYTHONNOUSERSITE` or the `-s`
   option.

   **See also:**

      `370` -- Per user site-packages directory

**`PYTHONEXECUTABLE`**

   If this environment variable is set, `sys.argv[0]` will be set to its
   value instead of the value got through the C runtime.  Only works on
   macOS.

**`PYTHONWARNINGS`**

   This is equivalent to the `-W` option. If set to a comma
   separated string, it is equivalent to specifying `-W` multiple
   times, with filters later in the list taking precedence over those earlier
   in the list.

   The simplest settings apply a particular action unconditionally to all
   warnings emitted by a process (even those that are otherwise ignored by
   default):

```python
PYTHONWARNINGS=default  # Warn once per call location
PYTHONWARNINGS=error    # Convert to exceptions
PYTHONWARNINGS=always   # Warn every time
PYTHONWARNINGS=all      # Same as PYTHONWARNINGS=always
PYTHONWARNINGS=module   # Warn once per calling module
PYTHONWARNINGS=once     # Warn once per Python process
PYTHONWARNINGS=ignore   # Never warn
```

   See `warning-filter` and `describing-warning-filters` for more
   details.

   Changed in version 3.15
      Added regular expression support for *message* and *module*.

**`PYTHONFAULTHANDLER`**

   If this environment variable is set to a non-empty string,
   `faulthandler.enable` is called at startup: install a handler for
   `signal.SIGSEGV`, `signal.SIGFPE`,
   `signal.SIGABRT`, `signal.SIGBUS` and
   `signal.SIGILL` signals to dump the Python traceback.
   This is equivalent to `-X` `faulthandler` option.

   New in version 3.3

**`PYTHONTRACEMALLOC`**

   If this environment variable is set to a non-empty string, start tracing
   Python memory allocations using the `tracemalloc` module. The value of
   the variable is the maximum number of frames stored in a traceback of a
   trace. For example, `PYTHONTRACEMALLOC=1` stores only the most recent
   frame.
   See the `tracemalloc.start` function for more information.
   This is equivalent to setting the `-X` `tracemalloc` option.

   New in version 3.4

**`PYTHONPROFILEIMPORTTIME`**

   If this environment variable is set to `1`, Python will show
   how long each import takes. If set to `2`, Python will include output for
   imported modules that have already been loaded.
   This is equivalent to setting the `-X` `importtime` option.

   New in version 3.7

   Changed in version 3.14

      Added `PYTHONPROFILEIMPORTTIME=2` to also trace imports of loaded modules.

**`PYTHONASYNCIODEBUG`**

   If this environment variable is set to a non-empty string, enable the
   `debug mode` of the `asyncio` module.

   New in version 3.4

**`PYTHONMALLOC`**

   Set the Python memory allocators and/or install debug hooks.

   Set the family of memory allocators used by Python:

   * `default`: use the `default memory allocators`.
   * `malloc`: use the `malloc` function of the C library
     for all domains (`PYMEM_DOMAIN_RAW`, `PYMEM_DOMAIN_MEM`,
     `PYMEM_DOMAIN_OBJ`).
   * `pymalloc`: use the `pymalloc allocator` for
     `PYMEM_DOMAIN_MEM` and `PYMEM_DOMAIN_OBJ` domains and use
     the `malloc` function for the `PYMEM_DOMAIN_RAW` domain.
   * `mimalloc`: use the `mimalloc allocator` for
     `PYMEM_DOMAIN_MEM` and `PYMEM_DOMAIN_OBJ` domains and use
     the `malloc` function for the `PYMEM_DOMAIN_RAW` domain.

   Install `debug hooks`:

   * `debug`: install debug hooks on top of the `default memory
     allocators`.
   * `malloc_debug`: same as `malloc` but also install debug hooks.
   * `pymalloc_debug`: same as `pymalloc` but also install debug hooks.
   * `mimalloc_debug`: same as `mimalloc` but also install debug hooks.

   **Note:**

      In the `free-threaded` build, the `malloc`,
      `malloc_debug`, `pymalloc`, and `pymalloc_debug` values are not
      supported.  Only `default`, `debug`, `mimalloc`, and
      `mimalloc_debug` are accepted.

   New in version 3.6

   Changed in version 3.7
      Added the `"default"` allocator.

**`PYTHONMALLOCSTATS`**

   If set to a non-empty string, Python will print statistics of the
   `pymalloc memory allocator` or the
   `mimalloc memory allocator` (whichever is in use)
   every time a new object arena is created, and on shutdown.

   This variable is ignored if the `PYTHONMALLOC` environment variable
   is used to force the `malloc` allocator of the C library, or if
   Python is configured without both `pymalloc` and `mimalloc` support.

   Changed in version 3.6
      This variable can now also be used on Python compiled in release mode.
      It now has no effect if set to an empty string.

**`PYTHON_PYMALLOC_HUGEPAGES`**

   If set to a non-zero integer, enable huge page support for
   `pymalloc` arenas.  Set to `0` or unset to disable.
   Python must be compiled with `--with-pymalloc-hugepages` for this
   variable to have any effect.

   When enabled, arena allocation uses `MAP_HUGETLB` (Linux) or
   `MEM_LARGE_PAGES` (Windows) with automatic fallback to regular pages if
   huge pages are not available.

   **Warning:**

      On Linux, if the huge-page pool is exhausted, page faults — including
      copy-on-write faults triggered by `os.fork` — deliver `SIGBUS`
      and kill the process.  Only enable this in environments where the
      huge-page pool is properly sized and fork-safety is not a concern.

      On Windows you need a special privilege. See the
      [Windows documentation for large pages](https://learn.microsoft.com/windows/win32/memory/large-page-support)
      for details. Python will fail on startup if the required privilege
      [SeLockMemoryPrivilege](https://learn.microsoft.com/previous-versions/windows/it-pro/windows-10/security/threat-protection/security-policy-settings/lock-pages-in-memory)
      is not held by the user.

   New in version 3.15

**`PYTHONLEGACYWINDOWSFSENCODING`**

   If set to a non-empty string, the default `filesystem encoding and
   error handler` mode will revert to their pre-3.6 values of 'mbcs' and
   'replace', respectively.  Otherwise, the new defaults 'utf-8' and
   'surrogatepass' are used.

   New in version 3.6
      See `529` for more details.

**`PYTHONLEGACYWINDOWSSTDIO`**

   If set to a non-empty string, does not use the new console reader and
   writer. This means that Unicode characters will be encoded according to
   the active console code page, rather than using utf-8.

   This variable is ignored if the standard streams are redirected (to files
   or pipes) rather than referring to console buffers.

   New in version 3.6

**`PYTHONCOERCECLOCALE`**

   If set to the value `0`, causes the main Python command line application
   to skip coercing the legacy ASCII-based C and POSIX locales to a more
   capable UTF-8 based alternative.

   If this variable is *not* set (or is set to a value other than `0`), the
   `LC_ALL` locale override environment variable is also not set, and the
   current locale reported for the `LC_CTYPE` category is either the default
   `C` locale, or else the explicitly ASCII-based `POSIX` locale, then the
   Python CLI will attempt to configure the following locales for the
   `LC_CTYPE` category in the order listed before loading the interpreter
   runtime:

   * `C.UTF-8`
   * `C.utf8`
   * `UTF-8`

   If setting one of these locale categories succeeds, then the `LC_CTYPE`
   environment variable will also be set accordingly in the current process
   environment before the Python runtime is initialized. This ensures that in
   addition to being seen by both the interpreter itself and other locale-aware
   components running in the same process (such as the GNU `readline`
   library), the updated setting is also seen in subprocesses (regardless of
   whether or not those processes are running a Python interpreter), as well as
   in operations that query the environment rather than the current C locale
   (such as Python's own `locale.getdefaultlocale`).

   Configuring one of these locales (either explicitly or via the above
   implicit locale coercion) automatically enables the `surrogateescape`
   `error handler` for `sys.stdin` and
   `sys.stdout` (`sys.stderr` continues to use `backslashreplace`
   as it does in any other locale). This stream handling behavior can be
   overridden using `PYTHONIOENCODING` as usual.

   For debugging purposes, setting `PYTHONCOERCECLOCALE=warn` will cause
   Python to emit warning messages on `stderr` if either the locale coercion
   activates, or else if a locale that *would* have triggered coercion is
   still active when the Python runtime is initialized.

   Also note that even when locale coercion is disabled, or when it fails to
   find a suitable target locale, `PYTHONUTF8` will still activate by
   default in legacy ASCII-based locales. Both features must be disabled in
   order to force the interpreter to use `ASCII` instead of `UTF-8` for
   system interfaces.

   New in version 3.7
      See `538` for more details.

**`PYTHONDEVMODE`**

   If this environment variable is set to a non-empty string, enable
   `Python Development Mode`, introducing additional runtime
   checks that are too expensive to be enabled by default.
   This is equivalent to setting the `-X` `dev` option.

   New in version 3.7

**`PYTHONUTF8`**

   If set to `1`, enable the `Python UTF-8 Mode`.

   If set to `0`, disable the `Python UTF-8 Mode`.

   Setting any other non-empty string causes an error during interpreter
   initialisation.

   New in version 3.7

**`PYTHONWARNDEFAULTENCODING`**

   If this environment variable is set to a non-empty string, issue a
   `EncodingWarning` when the locale-specific default encoding is used.

   See `io-encoding-warning` for details.

   New in version 3.10

**`PYTHONNODEBUGRANGES`**

   If this variable is set, it disables the inclusion of the tables mapping
   extra location information (end line, start column offset and end column
   offset) to every instruction in code objects. This is useful when smaller
   code objects and pyc files are desired as well as suppressing the extra visual
   location indicators when the interpreter displays tracebacks.

   New in version 3.11

**`PYTHONPERFSUPPORT`**

   If this variable is set to a nonzero value, it enables support for
   the Linux `perf` profiler so Python calls can be detected by it.

   If set to `0`, disable Linux `perf` profiler support.

   See also the `-X perf` command-line option
   and `perf_profiling`.

   New in version 3.12

**`PYTHON_PERF_JIT_SUPPORT`**

   If this variable is set to a nonzero value, it enables support for
   the Linux `perf` profiler so Python calls can be detected by it
   using DWARF information.

   If set to `0`, disable Linux `perf` profiler support.

   See also the `-X perf_jit` command-line option
   and `perf_profiling`.

   New in version 3.13

**`PYTHON_DISABLE_REMOTE_DEBUG`**

   If this variable is set to a non-empty string, it disables the remote
   debugging feature described in `768`. This includes both the functionality
   to schedule code for execution in another process and the functionality to
   receive code for execution in the current process.

   See also the `-X disable-remote-debug` command-line option.

   New in version 3.14

**`PYTHON_CPU_COUNT`**

   If this variable is set to a positive integer, it overrides the return
   values of `os.cpu_count` and `os.process_cpu_count`.

   See also the `-X cpu_count` command-line option.

   New in version 3.13

**`PYTHON_FROZEN_MODULES`**

   If this variable is set to `on` or `off`, it determines whether or not
   frozen modules are ignored by the import machinery.  A value of `on` means
   they get imported and `off` means they are ignored.  The default is `on`
   for non-debug builds (the normal case) and `off` for debug builds.
   Note that the `importlib_bootstrap` and
   `importlib_bootstrap_external` frozen modules are always used, even
   if this flag is set to `off`.

   See also the `-X frozen_modules` command-line option.

   New in version 3.13

**`PYTHON_COLORS`**

   If this variable is set to `1`, the interpreter will colorize various kinds
   of output. Setting it to `0` deactivates this behavior.
   See also `using-on-controlling-color`.

   New in version 3.13

**`PYTHON_BASIC_REPL`**

   If this variable is set to any value, the interpreter will not attempt to
   load the Python-based `REPL` that requires `readline`, and will
   instead use the traditional parser-based `REPL`.

   New in version 3.13

**`PYTHON_BASIC_COMPLETER`**

   If this variable is set to any value, PyREPL will use `rlcompleter` to
   implement tab completion, instead of the default one which uses colors.

   New in version 3.15

**`PYTHON_HISTORY`**

   This environment variable can be used to set the location of a
   `.python_history` file (by default, it is `.python_history` in the
   user's home directory).

   New in version 3.13

**`PYTHON_GIL`**

   If this variable is set to `1`, the global interpreter lock (GIL) will be
   forced on. Setting it to `0` forces the GIL off (needs Python configured with
   the `--disable-gil` build option).

   See also the `-X gil` command-line option, which takes
   precedence over this variable, and `whatsnew313-free-threaded-cpython`.

   New in version 3.13

**`PYTHON_THREAD_INHERIT_CONTEXT`**

   If this variable is set to `1` then `threading.Thread` will,
   by default, use a copy of context of the caller of `Thread.start()`
   when starting.  Otherwise, new threads will start with an empty context.
   If unset, this variable defaults to `1` on free-threaded builds and to
   `0` otherwise.  See also `-X thread_inherit_context`.

   New in version 3.14

**`PYTHON_CONTEXT_AWARE_WARNINGS`**

   If set to `1` then the `warnings.catch_warnings` context
   manager will use a `contextvars.ContextVar` to store warnings
   filter state.  If unset, this variable defaults to `1` on
   free-threaded builds and to `0` otherwise.  See `-X
   context_aware_warnings`.

   New in version 3.14

**`PYTHON_PATHCONFIG_WARNINGS`**

   If true (`1`) then `sys-path-init` is allowed to log warnings into
   stderr. If false (`0`) suppress these warnings. Set to true by default.
   See also `-X pathconfig_warnings`.

   New in version 3.15

**`PYTHON_JIT`**

   On builds where experimental just-in-time compilation is available, this
   variable can force the JIT to be disabled (`0`) or enabled (`1`) at
   interpreter startup.

   New in version 3.13

**`PYTHON_TLBC`**

   If set to `1` enables thread-local bytecode. If set to `0` thread-local
   bytecode and the specializing interpreter are disabled.  Only applies to
   builds configured with `--disable-gil`.

   See also the `-X tlbc` command-line option.

   New in version 3.14

**`PYTHON_LAZY_IMPORTS`**

   Control lazy import behavior. The variable accepts two values.
   `all` makes eligible module-scope imports lazy by default.
   `normal` (the default) respects `lazy` and
   `module.__lazy_modules__`.
   The `lazy import restrictions` apply in both modes.

   See also the `-X lazy_imports` command-line option.

   New in version 3.15

### Debug-mode variables

**`PYTHONDUMPREFS`**

   If set, Python will dump objects and reference counts still alive after
   shutting down the interpreter.

   Needs Python configured with the `--with-trace-refs` build option.

**`PYTHONDUMPREFSFILE`**

   If set, Python will dump objects and reference counts still alive
   after shutting down the interpreter into a file under the path given
   as the value to this environment variable.

   Needs Python configured with the `--with-trace-refs` build option.

   New in version 3.11

**`PYTHON_PRESITE`**

   If this variable is set to a module, that module will be imported
   early in the interpreter lifecycle, before the `site` module is
   executed, and before the `__main__` module is created.
   Therefore, the imported module is not treated as `__main__`.

   This can be used to execute code early during Python initialization.

   To import a submodule, use `package.module` as the value, like in
   an import statement.

   See also the `-X presite` command-line option,
   which takes precedence over this variable.

   Needs Python configured with the `--with-pydebug` build option.

   Changed in version 3.15
      Accept also `module:func` entry point format.

   New in version 3.13

---
Source: Python documentation, https://docs.python.org/3/using/cmdline.html. Licence: PSF License 2, examples 0BSD.
