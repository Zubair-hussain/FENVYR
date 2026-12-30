# readline --- GNU readline interface

**`readline`**

--------------

The `readline` module defines a number of functions to facilitate
completion and reading/writing of history files from the Python interpreter.
This module can be used directly, or via the `rlcompleter` module, which
supports completion of Python identifiers at the interactive prompt.  Settings
made using  this module affect the behaviour of both the interpreter's
interactive prompt  and the prompts offered by the built-in `input`
function.

Readline keybindings may be configured via an initialization file, typically
`.inputrc` in your home directory.  See [Readline Init File](https://tiswww.cwru.edu/php/chet/readline/rluserman.html#Readline-Init-File)
in the GNU Readline manual for information about the format and
allowable constructs of that file, and the capabilities of the
Readline library in general.

**Note:**

  The underlying Readline library API may be implemented by
  the `editline` (`libedit`) library instead of GNU readline.
  On macOS the `readline` module detects which library is being used
  at run time.

  The configuration file for `editline` is different from that
  of GNU readline. If you programmatically load configuration strings
  you can use `backend` to determine which library is being used.

  If you use `editline`/`libedit` readline emulation on macOS, the
  initialization file located in your home directory is named
  `.editrc`. For example, the following content in `~/.editrc` will
  turn ON *vi* keybindings and TAB completion:

```python
python:bind -v
python:bind ^I rl_complete
```

  Also note that different libraries may use different history file formats.
  When switching the underlying library, existing history files may become
  unusable.

**`backend`**

   The name of the underlying Readline library being used, either
   `"readline"` or `"editline"`.

   New in version 3.13

**`READLINE_VERSION_INFO`**

   A named tuple containing the two components of the Readline library
   version that was used for building the module: *major* and *minor*.
   Both values are integers.
   The components can also be accessed by name,
   so `readline.READLINE_VERSION_INFO[0]` is equivalent to
   `readline.READLINE_VERSION_INFO.major` and so on.
   This may be different from the Readline library actually used at runtime,
   which is available as `readline_version_info`.

   With the `editline` backend, this is the version of the Readline
   interface emulated by libedit, not the version of libedit.

   New in version 3.16

**`readline_version_info`**

   A named tuple containing the version of the Readline library
   actually loaded by the interpreter,
   with the same fields as `READLINE_VERSION_INFO`.

   New in version 3.16

**`readline_version`**

   The version string of the Readline library actually loaded by the
   interpreter, like `'8.3'`.
   With the `editline` backend, this is `'EditLine wrapper'`.

   New in version 3.16

---
Source: Python documentation, https://docs.python.org/3/library/readline.html. Licence: PSF License 2, examples 0BSD.
