# Using Python on Windows: UTF-8 mode

New in version 3.7
Changed in version 3.15

   Python UTF-8 mode is now enabled by default (`686`).

Windows still uses legacy encodings for the system encoding (the ANSI Code
Page).  When the `Python UTF-8 Mode` is disabled, Python
uses the ANSI Code Page as the default encoding of text files, as
returned by `locale.getencoding`.

This may cause issues because UTF-8 is widely used on the internet
and most Unix systems, including WSL (Windows Subsystem for Linux).

The `Python UTF-8 Mode`, enabled by default, ignores the
system encoding and uses UTF-8 as the default text encoding.
When the `UTF-8 mode` is enabled, you can still use the
system encoding (the ANSI Code Page) via the "mbcs" codec.

You can disable the `Python UTF-8 Mode` via
the `-X utf8=0` command line option, or the `PYTHONUTF8=0` environment
variable.  See `PYTHONUTF8` for disabling UTF-8 mode, and
`setting-envvars` for how to modify environment variables.

   Adding `PYTHONUTF8={0,1}` to the default environment variables
   will affect all Python 3.7+ applications on your system.
   If you have any Python 3.7+ applications which rely on the legacy
   system encoding, it is recommended to set the environment variable
   temporarily or use the `-X utf8` command line option.

**Note:**
   Even when UTF-8 mode is disabled, Python uses UTF-8 by default
   on Windows for:

   * Console I/O including standard I/O (see `528` for details).
   * The `filesystem encoding`
     (see `529` for details).

---
Source: Python documentation, https://docs.python.org/3/using/windows.html. Licence: PSF License 2, examples 0BSD.
