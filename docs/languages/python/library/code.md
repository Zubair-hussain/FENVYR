# code --- Interpreter base classes

**`code`**

**Source code:** `Lib/code.py`

--------------

The `code` module provides facilities to implement read-eval-print loops in
Python.  Two classes and convenience functions are included which can be used to
build applications which provide an interactive interpreter prompt.

**`InteractiveInterpreter(locals=None)`**

   This class deals with parsing and interpreter state (the user's namespace); it
   does not deal with input buffering or prompting or input file naming (the
   filename is always passed in explicitly). The optional *locals* argument
   specifies a mapping to use as the namespace in which code will be executed;
   it defaults to a newly created dictionary with key `'__name__'` set to
   `'__console__'` and key `'__doc__'` set to `None`.

   Note that functions and classes objects created under an
   `InteractiveInterpreter` instance will belong to the namespace
   specified by *locals*.
   They are only pickleable if *locals* is the namespace of an existing
   module.

**`InteractiveConsole(locals=None, filename="<console>", *, local_exit=False)`**

   Closely emulate the behavior of the interactive Python interpreter. This class
   builds on `InteractiveInterpreter` and adds prompting using the familiar
   `sys.ps1` and `sys.ps2`, and input buffering. If *local_exit* is true,
   `exit()` and `quit()` in the console will not raise `SystemExit`, but
   instead return to the calling code.

   Changed in version 3.13
      Added *local_exit* parameter.

**`interact(banner=None, readfunc=None, local=None, exitmsg=None, local_exit=False)`**

   Convenience function to run a read-eval-print loop.  This creates a new
   instance of `InteractiveConsole` and sets *readfunc* to be used as
   the `InteractiveConsole.raw_input` method, if provided.  If *local* is
   provided, it is passed to the `InteractiveConsole` constructor for
   use as the default namespace for the interpreter loop.  If *local_exit* is provided,
   it is passed to the `InteractiveConsole` constructor.  The `InteractiveConsole.interact`
   method of the instance is then run with *banner* and *exitmsg* passed as the
   banner and exit message to use, if provided.  The console object is discarded
   after use.

   Changed in version 3.6
      Added *exitmsg* parameter.

   Changed in version 3.13
      Added *local_exit* parameter.

**`compile_command(source, filename="<input>", symbol="single")`**

   This function is useful for programs that want to emulate Python's interpreter
   main loop (a.k.a. the read-eval-print loop).  The tricky part is to determine
   when the user has entered an incomplete command that can be completed by
   entering more text (as opposed to a complete command or a syntax error).  This
   function *almost* always makes the same decision as the real interpreter main
   loop.

   *source* is the source string; *filename* is the optional filename from which
   source was read, defaulting to `'<input>'`; and *symbol* is the optional
   grammar start symbol, which should be `'single'` (the default), `'eval'`
   or `'exec'`.

   Returns a code object (the same as `compile(source, filename, symbol)`) if the
   command is complete and valid; `None` if the command is incomplete; raises
   `SyntaxError` if the command is complete and contains a syntax error, or
   raises `OverflowError` or `ValueError` if the command contains an
   invalid literal.

---
Source: Python documentation, https://docs.python.org/3/library/code.html. Licence: PSF License 2, examples 0BSD.
