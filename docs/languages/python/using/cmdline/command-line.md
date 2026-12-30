# Command line and environment: Command line

When invoking Python, you may specify any of these options:

```python
python [-bBdEhiIOPqRsSuvVWx?] [-c command | -m module-name | script | - ] [args]
```

The most common use case is, of course, a simple invocation of a script:

```python
python myscript.py
```

### Interface options

The interpreter interface resembles that of the UNIX shell, but provides some
additional methods of invocation:

* When called with standard input connected to a tty device, it prompts for
  commands and executes them until an EOF (an end-of-file character, you can
  produce that with `Ctrl-D` on UNIX or `Ctrl-Z, Enter` on Windows) is read.
  For more on interactive mode, see `tut-interac`.
* When called with a file name argument or with a file as standard input, it
  reads and executes a script from that file.
* When called with a directory name argument, it reads and executes an
  appropriately named script from that directory.
* When called with `-c command`, it executes the Python statement(s) given as
  *command*.  Here *command* may contain multiple statements separated by
  newlines.
* When called with `-m module-name`, the given module is located using the standard
  import mechanism and executed as a script.

In non-interactive mode, the entire input is parsed before it is executed.

An interface option terminates the list of options consumed by the interpreter,
all consecutive arguments will end up in `sys.argv` -- note that the first
element, subscript zero (`sys.argv[0]`), is a string reflecting the program's
source.

**`-c <command>`**

   Execute the Python code in *command*.  *command* can be one or more
   statements separated by newlines, with significant leading whitespace as in
   normal module code.

   If this option is given, the first element of `sys.argv` will be
   `"-c"` and the current directory will be added to the start of
   `sys.path` (allowing modules in that directory to be imported as top
   level modules).

   Changed in version 3.14
      *command* is automatically dedented before execution.

**`-m <module-name>`**

   Locate the module using the standard import mechanism and execute its contents
   as the `__main__` module.

   Since the argument is a *module* name, you must not give a file extension
   (`.py`).  The module name should be a valid absolute Python module name, but
   the implementation may not always enforce this (e.g. it may allow you to
   use a name that includes a hyphen).

   Package names (including namespace packages) are also permitted. When a
   package name is supplied instead
   of a normal module, the interpreter will execute `<pkg>.__main__` as
   the main module. This behaviour is deliberately similar to the handling
   of directories and zipfiles that are passed to the interpreter as the
   script argument.

   **Note:**

      This option cannot be used with built-in modules and extension modules
      written in C, since they do not have Python module files. However, it
      can still be used for precompiled modules, even if the original source
      file is not available.

   If this option is given, the first element of `sys.argv` will be the
   full path to the module file (while the module file is being located, the
   first element will be set to `"-m"`). As with the `-c` option,
   the current directory will be added to the start of `sys.path`.

   `sys.path` contains neither the current directory nor the user's
   site-packages directory. All `PYTHON*` environment variables are
   ignored, too.

   Many standard library modules contain code that is invoked on their execution
   as a script.  An example is the `timeit` module:

```python
python -m timeit -s "setup here" "benchmarked code here"
python -m timeit -h # for details
```

   **See also:**
      `runpy.run_module`
         Equivalent functionality directly available to Python code

      `338` -- Executing modules as scripts

   Changed in version 3.1
      Supply the package name to run a `__main__` submodule.

   Changed in version 3.4
      namespace packages are also supported

**`-`**

   Read commands from standard input (`sys.stdin`).  If standard input is
   a terminal, `-i` is implied.

   If this option is given, the first element of `sys.argv` will be
   `"-"` and the current directory will be added to the start of
   `sys.path`.

**`<script>`**

   Execute the Python code contained in *script*, which must be a filesystem
   path (absolute or relative) referring to either a Python file, a directory
   containing a `__main__.py` file, or a zipfile containing a
   `__main__.py` file.

   If this option is given, the first element of `sys.argv` will be the
   script name as given on the command line.

   If the script name refers directly to a Python file, the directory
   containing that file is added to the start of `sys.path`, and the
   file is executed as the `__main__` module.

   If the script name refers to a directory or zipfile, the script name is
   added to the start of `sys.path` and the `__main__.py` file in
   that location is executed as the `__main__` module.

   `sys.path` contains neither the script's directory nor the user's
   site-packages directory. All `PYTHON*` environment variables are
   ignored, too.

   **See also:**
      `runpy.run_path`
         Equivalent functionality directly available to Python code

If no interface option is given, `-i` is implied, `sys.argv[0]` is
an empty string (`""`) and the current directory will be added to the
start of `sys.path`.  Also, tab-completion and history editing is
automatically enabled, if available on your platform (see
`rlcompleter-config`).

**See also:** `tut-invoking`

Changed in version 3.4
   Automatic enabling of tab-completion and history editing.

### Generic options

**`-?`**

            -h
            --help

   Print a short description of all command line options and corresponding
   environment variables and exit.

**`--help-env`**

   Print a short description of Python-specific environment variables
   and exit.

   New in version 3.11

**`--help-xoptions`**

   Print a description of implementation-specific `-X` options
   and exit.

   New in version 3.11

**`--help-all`**

   Print complete usage information and exit.

   New in version 3.11

**`-V`**

            --version

   Print the Python version number and exit.  Example output could be:

```none
Python 3.8.0b2+
```

   When given twice, print more information about the build, like:

```none
Python 3.8.0b2+ (3.8:0c076caaa8, Apr 20 2019, 21:55:00)
[GCC 6.2.0 20161005]
```

   New in version 3.6
      The `-VV` option.

### Miscellaneous options

**`-b`**

   Issue a warning when converting `bytes` or `bytearray` to
   `str` without specifying encoding or comparing `bytes` or
   `bytearray` with `str` or `bytes` with `int`.
   Issue an error when the option is given twice (`-bb`).

   Changed in version 3.5
      Affects also comparisons of `bytes` with `int`.

   Deprecated since version 3.15

      Deprecate `-b` and `-bb` command line options
      and schedule them to become no-op in Python 3.17.
      These were primarily helpers for the Python 2 -> 3 transition.
      Starting with Python 3.17, no `BytesWarning` will be raised
      for these cases; use a type checker instead.

**`-B`**

   If given, Python won't try to write `.pyc` files on the
   import of source modules.  See also `PYTHONDONTWRITEBYTECODE`.

**`--check-hash-based-pycs defaultalwaysnever`**

   Control the validation behavior of hash-based `.pyc` files. See
   `pyc-invalidation`. When set to `default`, checked and unchecked
   hash-based bytecode cache files are validated according to their default
   semantics. When set to `always`, all hash-based `.pyc` files, whether
   checked or unchecked, are validated against their corresponding source
   file. When set to `never`, hash-based `.pyc` files are not validated
   against their corresponding source files.

   The semantics of timestamp-based `.pyc` files are unaffected by this
   option.

**`-d`**

   Turn on parser debugging output (for expert only).
   See also the `PYTHONDEBUG` environment variable.

   This option requires a `debug build of Python`, otherwise
   it's ignored.

**`-E`**

   Ignore all `PYTHON*` environment variables, e.g.
   `PYTHONPATH` and `PYTHONHOME`, that might be set.

   See also the `-P` and `-I` (isolated) options.

**`-i`**

   Enter interactive mode after execution.

   Using the `-i` option will enter interactive mode in any of the following circumstances\:

   * When a script is passed as first argument
   * When the `-c` option is used
   * When the `-m` option is used

   Interactive mode will start even when `sys.stdin` does not appear to be a terminal. The
   `PYTHONSTARTUP` file is not read.

   This can be useful to inspect global variables or a stack trace when a script
   raises an exception.  See also `PYTHONINSPECT`.

**`-I`**

   Run Python in isolated mode. This also implies `-E`, `-P`
   and `-s` options.

   In isolated mode, Python does not prepend the potentially unsafe path
   `sys._path0` to `sys.path`, and ignores all `PYTHON*`
   environment variables, e.g.  `PYTHONPATH` and `PYTHONHOME`,
   that might be set.
   Further restrictions may be imposed to prevent the user from injecting
   malicious code.

   New in version 3.4

**`-O`**

   Remove assert statements and any code conditional on the value of
   `__debug__`.  Augment the filename for compiled
   (`bytecode`) files by adding `.opt-1` before the `.pyc`
   extension (see `488`).  See also `PYTHONOPTIMIZE`.

   Changed in version 3.5
      Modify `.pyc` filenames according to `488`.

**`-OO`**

   Do `-O` and also discard docstrings.  Augment the filename
   for compiled (`bytecode`) files by adding `.opt-2` before the
   `.pyc` extension (see `488`).

   Changed in version 3.5
      Modify `.pyc` filenames according to `488`.

**`-P`**

   Don't prepend the potentially unsafe path `sys._path0` to
   `sys.path`.

   See also the `PYTHONSAFEPATH` environment variable, and `-E`
   and `-I` (isolated) options.

   New in version 3.11

**`-q`**

   Don't display the copyright and version messages even in interactive mode.

   New in version 3.2

**`-R`**

   Turn on hash randomization. This option only has an effect if the
   `PYTHONHASHSEED` environment variable is set to anything other
   than `random`, since hash randomization is enabled by default.

   On previous versions of Python, this option turns on hash randomization,
   so that the `object.__hash__` values of str and bytes objects
   are "salted" with an unpredictable random value.  Although they remain
   constant within an individual Python process, they are not predictable
   between repeated invocations of Python.

   Hash randomization is intended to provide protection against a
   denial-of-service caused by carefully chosen inputs that exploit the worst
   case performance of a dict construction, *O*\ (*n*\ `2`) complexity.  See
   https://ocert.org/advisories/ocert-2011-003.html for details.

   `PYTHONHASHSEED` allows you to set a fixed value for the hash
   seed secret.

   New in version 3.2.3

   Changed in version 3.7
      The option is no longer ignored.

**`-s`**

   Don't add the `user site-packages directory` to
   `sys.path`.

   See also `PYTHONNOUSERSITE`.

   **See also:**

      `370` -- Per user site-packages directory

**`-S`**

   Disable the import of the module `site` and the site-dependent
   manipulations of `sys.path` that it entails.  Also disable these
   manipulations if `site` is explicitly imported later (call
   `site.main` if you want them to be triggered).

**`-u`**

   Force the stdout and stderr streams to be unbuffered.  This option has no
   effect on the stdin stream.

   See also `PYTHONUNBUFFERED`.

   Changed in version 3.7
      The text layer of the stdout and stderr streams now is unbuffered.

**`-v`**

   Print a message each time a module is initialized, showing the place
   (filename or built-in module) from which it is loaded.  When given twice
   (`-vv`), print a message for each file that is checked for when
   searching for a module.  Also provides information on module cleanup at exit.

   Changed in version 3.10
      The `site` module reports the site-specific paths
      and `.pth` files being processed.

   See also `PYTHONVERBOSE`.

**`-W arg`**

   Warning control. Python's warning machinery by default prints warning
   messages to `sys.stderr`.

   The simplest settings apply a particular action unconditionally to all
   warnings emitted by a process (even those that are otherwise ignored by
   default):

```python
-Wdefault  # Warn once per call location
-Werror    # Convert to exceptions
-Walways   # Warn every time
-Wall      # Same as -Walways
-Wmodule   # Warn once per calling module
-Wonce     # Warn once per Python process
-Wignore   # Never warn
```

   The action names can be abbreviated as desired and the interpreter will
   resolve them to the appropriate action name. For example, `-Wi` is the
   same as `-Wignore`.

   The full form of argument is:

```python
action:message:category:module:lineno
```

   Empty fields match all values; trailing empty fields may be omitted. For
   example `-W ignore::DeprecationWarning` ignores all DeprecationWarning
   warnings.

   The *action* field is as explained above but only applies to warnings that
   match the remaining fields.

   The *message* field must match the start of the warning message;
   this match is case-insensitive.
   If it starts and ends with a forward slash (`/`), it specifies
   a regular expression, otherwise it specifies a literal string.

   The *category* field matches the warning category
   (ex: `DeprecationWarning`). This must be a class name; the match test
   whether the actual warning category of the message is a subclass of the
   specified warning category.

   The *module* field matches the (fully qualified) module name; this match is
   case-sensitive.
   If it starts and ends with a forward slash (`/`), it specifies
   a regular expression that the start of the fully qualified module name
   must match, otherwise it specifies a literal string that the fully
   qualified module name must be equal to.

   The *lineno* field matches the line number, where zero matches all line
   numbers and is thus equivalent to an omitted line number.

   Multiple `-W` options can be given; when a warning matches more than
   one option, the action for the last matching option is performed. Invalid
   invalid options when the first warning is issued).

   Warnings can also be controlled using the `PYTHONWARNINGS`
   environment variable and from within a Python program using the
   `warnings` module. For example, the `warnings.filterwarnings`
   function can be used to use a regular expression on the warning message.

   See `warning-filter` and `describing-warning-filters` for more
   details.

   Changed in version 3.15
      Added regular expression support for *message* and *module*.

**`-x`**

   Skip the first line of the source, allowing use of non-Unix forms of
   `#!cmd`.

   This can be used to turn a Python script into a Windows batch file.
   Similarly to adding a shebang line and setting the executable bit on Unix,
   the extension of the Python script can be changed to `.bat` and the
   following line can be added at the start of the script:

```batch
@py -x "%~f0" %* & exit /b
```

   Or, to specify the path to the Python interpreter explicitly:

```batch
@"C:\Path\to\python.exe" -x "%~f0" %* & exit /b
```

   Unlike a shebang line which is a Python comment, this line is not valid
   Python syntax, and the `-x` option is needed to skip it.

**`-X`**

   Reserved for various implementation-specific options.  CPython currently
   defines the following possible values:

   * `-X faulthandler` to enable `faulthandler`.
     See also `PYTHONFAULTHANDLER`.

     New in version 3.3

   * `-X showrefcount` to output the total reference count and number of used
     memory blocks when the program finishes or after each statement in the
     interactive interpreter. This only works on `debug builds`.

     New in version 3.4

   * `-X tracemalloc` to start tracing Python memory allocations using the
     `tracemalloc` module. By default, only the most recent frame is
     stored in a traceback of a trace. Use `-X tracemalloc=NFRAME` to start
     tracing with a traceback limit of *NFRAME* frames.
     See `tracemalloc.start` and `PYTHONTRACEMALLOC`
     for more information.

     New in version 3.4

   * `-X int_max_str_digits` configures the `integer string conversion
     length limitation`.  See also
     `PYTHONINTMAXSTRDIGITS`.

     New in version 3.11

   * `-X importtime` to show how long each import takes. It shows module
     name, cumulative time (including nested imports) and self time (excluding
     nested imports).  Note that its output may be broken in multi-threaded
     application.  Typical usage is `python -X importtime -c 'import asyncio'`.

     `-X importtime=2` enables additional output that indicates when an
     imported module has already been loaded.  In such cases, the string
     `cached` will be printed in both time columns.

     See also `PYTHONPROFILEIMPORTTIME`.

     New in version 3.7

     Changed in version 3.14

         Added `-X importtime=2` to also trace imports of loaded modules,
         and reserved values other than `1` and `2` for future use.

   * `-X dev`: enable `Python Development Mode`, introducing
     additional runtime checks that are too expensive to be enabled by
     default.  See also `PYTHONDEVMODE`.

     New in version 3.7

   * `-X utf8` enables the `Python UTF-8 Mode`.
     `-X utf8=0` explicitly disables `Python UTF-8 Mode`
     (even when it would otherwise activate automatically).
     See also `PYTHONUTF8`.

     New in version 3.7

   * `-X pycache_prefix=PATH` enables writing `.pyc` files to a parallel
     tree rooted at the given directory instead of to the code tree. See also
     `PYTHONPYCACHEPREFIX`.

     New in version 3.8

   * `-X warn_default_encoding` issues a `EncodingWarning` when the
     locale-specific default encoding is used for opening files.
     See also `PYTHONWARNDEFAULTENCODING`.

     New in version 3.10

   * `-X no_debug_ranges` disables the inclusion of the tables mapping extra
     location information (end line, start column offset and end column offset)
     to every instruction in code objects. This is useful when smaller code
     objects and pyc files are desired as well as suppressing the extra visual
     location indicators when the interpreter displays tracebacks. See also
     `PYTHONNODEBUGRANGES`.

     New in version 3.11

   * `-X frozen_modules` determines whether or not frozen modules are
     ignored by the import machinery.  A value of `on` means they get
     imported and `off` means they are ignored.  The default is `on`
     if this is an installed Python (the normal case).  If it's under
     development (running from the source tree) then the default is `off`.
     Note that the `importlib_bootstrap` and
     `importlib_bootstrap_external` frozen modules are always used, even
     if this flag is set to `off`. See also `PYTHON_FROZEN_MODULES`.

     New in version 3.11

   * `-X perf` enables support for the Linux `perf` profiler.
     When this option is provided, the `perf` profiler will be able to
     report Python calls. This option is only available on some platforms and
     will do nothing if is not supported on the current system. The default value
     is "off". See also `PYTHONPERFSUPPORT` and `perf_profiling`.

     New in version 3.12

   * `-X perf_jit` enables support for the Linux `perf` profiler with DWARF
     support. When this option is provided, the `perf` profiler will be able
     to report Python calls using DWARF information. This option is only available on
     some platforms and will do nothing if is not supported on the current
     system. The default value is "off". See also `PYTHON_PERF_JIT_SUPPORT`
     and `perf_profiling`.

     New in version 3.13

   * `-X disable-remote-debug` disables the remote debugging support as described
     in `768`.  This includes both the functionality to schedule code for
     execution in another process and the functionality to receive code for
     execution in the current process.

     This option is only available on some platforms and will do nothing
     if is not supported on the current system. See also
     `PYTHON_DISABLE_REMOTE_DEBUG` and `768`.

     New in version 3.14

   * `-X cpu_count={n}` overrides `os.cpu_count`,
     `os.process_cpu_count`, and `multiprocessing.cpu_count`.
     *n* must be greater than or equal to 1.
     This option may be useful for users who need to limit CPU resources of a
     container system. See also `PYTHON_CPU_COUNT`.
     If *n* is `default`, nothing is overridden.

     New in version 3.13

   * `-X presite={module}` or `-X presite={module:func}` specifies
     an entry point that should be executed before the `site` module is
     executed and before the
     `__main__` module exists.  Therefore, the imported module isn't
     `__main__`. This can be used to execute code early during Python
     initialization. Python needs to be `built in debug mode`
     for this option to exist.  See also `PYTHON_PRESITE`.

     Changed in version 3.15
        Accept also `module:func` entry point format.

     New in version 3.13

   * `-X gil={0,1}` forces the GIL to be disabled or enabled,
     respectively. Setting to `0` is only available in builds configured with
     `whatsnew313-free-threaded-cpython`.

     New in version 3.13

   * `-X thread_inherit_context={0,1}` causes `threading.Thread`
     to, by default, use a copy of context of the caller of
     `Thread.start()` when starting.  Otherwise, threads will start
     with an empty context.  If unset, the value of this option defaults
     to `1` on free-threaded builds and to `0` otherwise.  See also
     `PYTHON_THREAD_INHERIT_CONTEXT`.

     New in version 3.14

   * `-X context_aware_warnings={0,1}` causes the
     `warnings.catch_warnings` context manager to use a
     `contextvars.ContextVar` to store warnings filter state.  If
     unset, the value of this option defaults to `1` on free-threaded builds
     and to `0` otherwise.  See also `PYTHON_CONTEXT_AWARE_WARNINGS`.

     New in version 3.14

   * `-X pathconfig_warnings={0,1}` if true (`1`) then
     `sys-path-init` is allowed to log warnings into stderr.
     If false (`0`) suppress these warnings. Set to true by default.
     See also `PYTHON_PATHCONFIG_WARNINGS`.

     New in version 3.15

   * `-X tlbc={0,1}` enables (1, the default) or disables (0) thread-local
     bytecode in builds configured with `--disable-gil`.  When disabled,
     this also disables the specializing interpreter.  See also
     `PYTHON_TLBC`.

     New in version 3.14

   * `-X lazy_imports={all,normal}` controls lazy import behavior.
     `all` makes eligible module-scope imports lazy by default.
     `normal` (the default) respects `lazy` and
     `module.__lazy_modules__`.
     The `lazy import restrictions` apply in both modes.
     See also `PYTHON_LAZY_IMPORTS` and `sys.set_lazy_imports`.

     New in version 3.15

   It also allows passing arbitrary values and retrieving them through the
   `sys._xoptions` dictionary.

   New in version 3.2

   Changed in version 3.9
      Removed the `-X showalloccount` option.

   Changed in version 3.10
      Removed the `-X oldparser` option.

   and now has no special meaning.

### Controlling color

The Python interpreter is configured by default to use colors to highlight
output in certain situations such as when displaying tracebacks. This
behavior can be controlled by setting different environment variables.

Setting the environment variable `TERM` to `dumb` will disable color.

If the FORCE_COLOR_ environment variable is set, then color will be
enabled regardless of the value of TERM. This is useful on CI systems which
aren’t terminals but can still display ANSI escape sequences.

If the NO_COLOR_ environment variable is set, Python will disable all color
in the output. This takes precedence over `FORCE_COLOR`.

All these environment variables are used also by other tools to control color
output. To control the color output only in the Python interpreter, the
`PYTHON_COLORS` environment variable can be used. This variable takes
precedence over `NO_COLOR`, which in turn takes precedence over
`FORCE_COLOR`.

---
Source: Python documentation, https://docs.python.org/3/using/cmdline.html. Licence: PSF License 2, examples 0BSD.
