# io --- Core tools for working with streams: High-level module interface

**`DEFAULT_BUFFER_SIZE`**

   An int containing the default buffer size used by the module's buffered I/O
   classes.  `open` uses the file's blksize (as obtained by
   `os.stat`) if possible.

**`open(file, mode='r', buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)`**

   This is an alias for the builtin `open` function.

**`open_code(path)`**

   Opens the provided file with mode `'rb'`. This function should be used
   when the intent is to treat the contents as executable code.

   *path* should be a `str` and an absolute path.

   The behavior of this function may be overridden by an earlier call to the
   `PyFile_SetOpenCodeHook`. However, assuming that *path* is a
   `str` and an absolute path, `open_code(path)` should always behave
   the same as `open(path, 'rb')`. Overriding the behavior is intended for
   additional validation or preprocessing of the file.

   New in version 3.8

**`text_encoding(encoding, stacklevel=2, /)`**

   This is a helper function for callables that use `open` or
   `TextIOWrapper` and have an `encoding=None` parameter.

   This function returns *encoding* if it is not `None`.
   Otherwise, it returns `"locale"` or `"utf-8"` depending on
   `UTF-8 Mode`.

   This function emits an `EncodingWarning` if
   `sys.flags.warn_default_encoding` is true and *encoding*
   is `None`. *stacklevel* specifies where the warning is emitted.
   For example:

```python
def read_text(path, encoding=None):
    encoding = io.text_encoding(encoding)  # stacklevel=2
    with open(path, encoding=encoding) as f:
        return f.read()
```

   In this example, an `EncodingWarning` is emitted for the caller of
   `read_text()`.

   See `io-text-encoding` for more information.

   New in version 3.10

   Changed in version 3.11
      `text_encoding` returns "utf-8" when UTF-8 mode is enabled and
      *encoding* is `None`.

**`BlockingIOError`**

   This is a compatibility alias for the builtin `BlockingIOError`
   exception.

**`UnsupportedOperation`**

   An exception inheriting `OSError` and `ValueError` that is raised
   when an unsupported operation is called on a stream.

**See also:**

   `sys`
       contains the standard IO streams: `sys.stdin`, `sys.stdout`,
       and `sys.stderr`.

---
Source: Python documentation, https://docs.python.org/3/library/io.html. Licence: PSF License 2, examples 0BSD.
