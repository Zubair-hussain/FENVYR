# pdb --- The Python Debugger: Command-line interface

You can also invoke `pdb` from the command line to debug other scripts.  For
example:

```python
python -m pdb [-c command] (-m module | -p pid | pyfile) [args ...]
```

When invoked as a module, pdb will automatically enter post-mortem debugging if
the program being debugged exits abnormally.  After post-mortem debugging (or
after normal exit of the program), pdb will restart the program.  Automatic
restarting preserves pdb's state (such as breakpoints) and in most cases is more
useful than quitting the debugger upon program's exit.

**`-c, --command <command>`**

   To execute commands as if given in a `.pdbrc` file; see
   `debugger-commands`.

   Changed in version 3.2
      Added the `-c` option.

**`-m <module>`**

   To execute modules similar to the way `python -m` does. As with a script,
   the debugger will pause execution just before the first line of the module.

   Changed in version 3.7
      Added the `-m` option.

**`-p, --pid <pid>`**

   Attach to the process with the specified PID.

   New in version 3.14

To attach to a running Python process for remote debugging, use the `-p` or
`--pid` option with the target process's PID:

```python
python -m pdb -p 1234
```

**Note:**

   Attaching to a process that is blocked in a system call or waiting for I/O
   will only work once the next bytecode instruction is executed or when the
   process receives a signal.

Typical usage to execute a statement under control of the debugger is:

```python
>>> import pdb
>>> def f(x):
...     print(1 / x)
>>> pdb.run("f(2)")
> <string>(1)<module>()
(Pdb) continue
0.5
>>>
```

The typical usage to inspect a crashed program is:

```python
>>> import pdb
>>> def f(x):
...     print(1 / x)
...
>>> f(0)
Traceback (most recent call last):
  File "<stdin>", line 1, in <module>
  File "<stdin>", line 2, in f
ZeroDivisionError: division by zero
>>> pdb.pm()
> <stdin>(2)f()
(Pdb) p x
0
(Pdb)
```

Changed in version 3.13
   The implementation of `667` means that name assignments made via `pdb`
   will immediately affect the active scope, even when running inside an
   `optimized scope`.

The module defines the following functions; each enters the debugger in a
slightly different way:

**`run(statement, globals=None, locals=None)`**

   Execute the *statement* (given as a string or a code object) under debugger
   control.  The debugger prompt appears before any code is executed; you can
   set breakpoints and type `continue`, or you can step through the
   statement using `step` or `next` (all these commands are
   explained below).  The optional *globals* and *locals* arguments specify the
   environment in which the code is executed; by default the dictionary of the
   module `__main__` is used.  (See the explanation of the built-in
   `exec` or `eval` functions.)

**`runeval(expression, globals=None, locals=None)`**

   Evaluate the *expression* (given as a string or a code object) under debugger
   control.  When `runeval` returns, it returns the value of the
   *expression*.  Otherwise this function is similar to `run`.

**`runcall(function, *args, **kwds)`**

   Call the *function* (a function or method object, not a string) with the
   given arguments.  When `runcall` returns, it returns whatever the
   function call returned.  The debugger prompt appears as soon as the function
   is entered.

**`set_trace(*, header=None, commands=None)`**

   Enter the debugger at the calling stack frame.  This is useful to hard-code
   a breakpoint at a given point in a program, even if the code is not
   otherwise being debugged (e.g. when an assertion fails).  If given,
   *header* is printed to the console just before debugging begins.
   The *commands* argument, if given, is a list of commands to execute
   when the debugger starts.

   Changed in version 3.7
      The keyword-only argument *header*.

   Changed in version 3.13
      `set_trace` will enter the debugger immediately, rather than
      on the next line of code to be executed.

   New in version 3.14
      The *commands* argument.

   Asynchronous version of `set_trace`. This function should be used inside
   a `coroutine function` with `await`. For instance:

```python
async def f():
    await pdb.set_trace_async()
```

   `await` statements are supported if the debugger is invoked by this function.

   New in version 3.14

**`post_mortem(t=None)`**

   Enter post-mortem debugging of the given exception or
   `traceback object`. If no value is given, it uses
   the exception that is currently being handled, or raises `ValueError` if
   there isn’t one.

   Changed in version 3.13
      Support for exception objects was added.

**`pm()`**

   Enter post-mortem debugging of the exception found in
   `sys.last_exc`.

**`set_default_backend(backend)`**

   There are two supported backends for pdb: `'settrace'` and `'monitoring'`.
   See `bdb.Bdb` for details. The user can set the default backend to
   use if none is specified when instantiating `Pdb`. If no backend is
   specified, the default is `'settrace'`.

   **Note:**

      `breakpoint` and `set_trace` will not be affected by this
      function. They always use `'monitoring'` backend.

   New in version 3.14

**`get_default_backend()`**

   Returns the default backend for pdb.

   New in version 3.14

The `run*` functions and `set_trace` are aliases for instantiating the
`Pdb` class and calling the method of the same name.  If you want to
access further features, you have to do this yourself:

**`Pdb(completekey='tab', stdin=None, stdout=None, skip=None, \`**

               nosigint=False, readrc=True, mode=None, backend=None, colorize=False)

   `Pdb` is the debugger class.

   The *completekey*, *stdin* and *stdout* arguments are passed to the
   underlying `cmd.Cmd` class; see the description there.

   The *skip* argument, if given, must be an iterable of glob-style module name
   patterns.  The debugger will not step into frames that originate in a module
   that matches one of these patterns. [1]_

   By default, Pdb sets a handler for the SIGINT signal (which is sent when the
   user presses `Ctrl-C` on the console) when you resume execution with
   `continue`, `next`, `until`, or `return`.
   This allows you to break into the debugger again by pressing `Ctrl-C`.  If you
   want Pdb not to touch the SIGINT handler, set *nosigint* to true.

   The *readrc* argument defaults to true and controls whether Pdb will load
   .pdbrc files from the filesystem.

   The *mode* argument specifies how the debugger was invoked.
   It impacts the workings of some debugger commands.
   Valid values are `'inline'` (used by the breakpoint() builtin),
   `'cli'` (used by the command line invocation)
   or `None` (for backwards compatible behaviour, as before the *mode*
   argument was added).

   The *backend* argument specifies the backend to use for the debugger. If `None`
   is passed, the default backend will be used. See `set_default_backend`.
   Otherwise the supported backends are `'settrace'` and `'monitoring'`.

   The *colorize* argument, if set to `True`, will enable colorized output in the
   debugger, if color is supported. This will highlight source code displayed in pdb.

   Example call to enable tracing with *skip*:

```python
import pdb; pdb.Pdb(skip=['django.*']).set_trace()
```

   Changed in version 3.1
      Added the *skip* parameter.

   Changed in version 3.2
      Added the *nosigint* parameter.
      Previously, a SIGINT handler was never set by Pdb.

   Changed in version 3.6
      The *readrc* argument.

   New in version 3.14
      Added the *mode* argument.

   New in version 3.14
      Added the *backend* argument.

   New in version 3.14
      Added the *colorize* argument.

   Changed in version 3.14
      Inline breakpoints like `breakpoint` or `pdb.set_trace` will
      always stop the program at calling frame, ignoring the *skip* pattern (if any).

   Changed in version 3.16
      SIGINT handling also applies to `next`, `until`, and
      `return`.

   **`run(statement, globals=None, locals=None)`**

               runeval(expression, globals=None, locals=None)
               runcall(function, *args, **kwds)
               set_trace()

      See the documentation for the functions explained above.

---
Source: Python documentation, https://docs.python.org/3/library/pdb.html. Licence: PSF License 2, examples 0BSD.
