# os --- Miscellaneous operating system interfaces: Python UTF-8 Mode

New in version 3.7
   See `540` for more details.

Changed in version 3.15

   Python UTF-8 mode is now enabled by default (`686`).
   It may be disabled by setting `PYTHONUTF8=0` as
   an environment variable or by using the `-X utf8=0` command line option.

The Python UTF-8 Mode ignores the `locale encoding` and forces the usage
of the UTF-8 encoding:

* Use UTF-8 as the `filesystem encoding`.
* `sys.getfilesystemencoding` returns `'utf-8'`.
* `locale.getpreferredencoding` returns `'utf-8'` (the *do_setlocale*
  argument has no effect).
* `sys.stdin`, `sys.stdout`, and `sys.stderr` all use
  UTF-8 as their text encoding, with the `surrogateescape`
  `error handler` being enabled for `sys.stdin`
  and `sys.stdout` (`sys.stderr` continues to use
  `backslashreplace` as it does in the default locale-aware mode)
* On Unix, `os.device_encoding` returns `'utf-8'` rather than the
  device encoding.

Note that the standard stream settings in UTF-8 mode can be overridden by
`PYTHONIOENCODING` (just as they can be in the default locale-aware
mode).

As a consequence of the changes in those lower level APIs, other higher
level APIs also exhibit different default behaviours:

* Command line arguments, environment variables and filenames are decoded
  to text using the UTF-8 encoding.
* `os.fsdecode` and `os.fsencode` use the UTF-8 encoding.
* `open`, `io.open`, and `codecs.open` use the UTF-8
  encoding by default. However, they still use the strict error handler by
  default so that attempting to open a binary file in text mode is likely
  to raise an exception rather than producing nonsense data.

The `Python UTF-8 Mode` is enabled by default.
It can be disabled using the `-X utf8=0` command line
option or the `PYTHONUTF8=0` environment variable.
The Python UTF-8 Mode can only be disabled at Python startup. Its value
can be read from `sys.flags.utf8_mode`.

If the UTF-8 mode is disabled, the interpreter defaults to using
the current locale settings, *unless* the current locale is identified
as a legacy ASCII-based locale (as described for `PYTHONCOERCECLOCALE`),
and locale coercion is either disabled or fails.
In such legacy locales, the interpreter will default to enabling UTF-8 mode
unless explicitly instructed not to do so.

See also the `UTF-8 mode on Windows`
and the `filesystem encoding and error handler`.

---
Source: Python documentation, https://docs.python.org/3/library/os.html. Licence: PSF License 2, examples 0BSD.
