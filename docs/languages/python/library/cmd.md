# cmd --- Support for line-oriented command interpreters

**`cmd`**

**Source code:** `Lib/cmd.py`

--------------

The `Cmd` class provides a simple framework for writing line-oriented
command interpreters.  These are often useful for test harnesses, administrative
tools, and prototypes that will later be wrapped in a more sophisticated
interface.

A command interpreter built with `Cmd` typically presents the user
with an interactive prompt, reads input one line at a time, and dispatches each
command to a method named `do_` followed by the command name.  For example,
the `help` command is handled by the `Cmd.do_help` method.  Apart from
the built-in `help` command, most of the interpreter's behavior is defined by
the `do_*` methods you add in your own subclass.

**`Cmd(completekey='tab', stdin=None, stdout=None)`**

   A `Cmd` instance or subclass instance is a line-oriented interpreter
   framework.  There is no good reason to instantiate `Cmd` itself; rather,
   it's useful as a superclass of an interpreter class you define yourself in order
   to inherit `Cmd`'s methods and encapsulate action methods.

   The optional argument *completekey* is the `readline` name of a completion
   key; it defaults to `Tab`. If *completekey* is not `None` and
   `readline` is available, command completion is done automatically.

   The default, `'tab'`, is treated specially, so that it refers to the
   `Tab` key on every `readline.backend`.
   Specifically, if `readline.backend` is `editline`,
   `Cmd` will use `'^I'` instead of `'tab'`.
   Note that other values are not treated this way, and might only work
   with a specific backend.

   The optional arguments *stdin* and *stdout* specify the  input and output file
   objects that the Cmd instance or subclass  instance will use for input and
   output. If not specified, they will default to `sys.stdin` and
   `sys.stdout`.

   If you want a given *stdin* to be used, make sure to set the instance's
   `use_rawinput` attribute to `False`, otherwise *stdin* will be
   ignored.

   Changed in version 3.13
      `completekey='tab'` is replaced by `'^I'` for `editline`.

---
Source: Python documentation, https://docs.python.org/3/library/cmd.html. Licence: PSF License 2, examples 0BSD.
