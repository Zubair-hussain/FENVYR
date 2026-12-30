# zipfile --- Work with ZIP archives: Path objects

**`Path(root, at='')`**

   Construct a Path object from a `root` zipfile (which may be a
   `ZipFile` instance or `file` suitable for passing to
   the `ZipFile` constructor).

   `at` specifies the location of this Path within the zipfile,
   e.g. 'dir/file.txt', 'dir/', or ''. Defaults to the empty string,
   indicating the root.

   **Note:**
      The `Path` class does not sanitize filenames within the ZIP archive. Unlike
      the `ZipFile.extract` and `ZipFile.extractall` methods, it is the
      caller's responsibility to validate or sanitize filenames to prevent path traversal
      vulnerabilities (for example, absolute paths or paths with ".." components). When handling
      untrusted archives, consider resolving filenames using `os.path.abspath`
      and checking against the target directory with `os.path.commonpath`.

Path objects expose the following features of `pathlib.Path`
objects:

Path objects are traversable using the `/` operator or `joinpath`.

**`Path.name`**

   The final path component.

**`Path.open(mode='r', *, pwd, **)`**

   Invoke `ZipFile.open` on the current path.
   Allows opening for read or write, text or binary
   through supported modes: 'r', 'w', 'rb', 'wb'.
   Positional and keyword arguments are passed through to
   `io.TextIOWrapper` when opened as text and
   ignored otherwise.
   `pwd` is the `pwd` parameter to
   `ZipFile.open`.

   Changed in version 3.9
      Added support for text and binary modes for open. Default
      mode is now text.

   Changed in version 3.11.2
      The `encoding` parameter can be supplied as a positional argument
      without causing a `TypeError`. As it could in 3.9. Code needing to
      be compatible with unpatched 3.10 and 3.11 versions must pass all
      `io.TextIOWrapper` arguments, `encoding` included, as keywords.

**`Path.iterdir()`**

   Enumerate the children of the current directory.

   Changed in version 3.16
      Raises `NotADirectoryError` when the current context does not
      reference a directory. Previously, it raised `ValueError`.

**`Path.is_dir()`**

   Return `True` if the current context references a directory.

**`Path.is_file()`**

   Return `True` if the current context references a file.

**`Path.is_symlink()`**

   Return `True` if the current context references a symbolic link.

   New in version 3.12

   Changed in version 3.13
      Previously, `is_symlink` would unconditionally return `False`.

**`Path.exists()`**

   Return `True` if the current context references a file or
   directory in the zip file.

**`Path.suffix`**

   The last dot-separated portion of the final component, if any.
   This is commonly called the file extension.

   New in version 3.11
      Added `Path.suffix` property.

**`Path.stem`**

   The final path component, without its suffix.

   New in version 3.11
      Added `Path.stem` property.

**`Path.suffixes`**

   A list of the path’s suffixes, commonly called file extensions.

   New in version 3.11
      Added `Path.suffixes` property.

**`Path.read_text(*, **)`**

   Read the current file as unicode text. Positional and
   keyword arguments are passed through to
   `io.TextIOWrapper` (except `buffer`, which is
   implied by the context).

   Changed in version 3.11.2
      The `encoding` parameter can be supplied as a positional argument
      without causing a `TypeError`. As it could in 3.9. Code needing to
      be compatible with unpatched 3.10 and 3.11 versions must pass all
      `io.TextIOWrapper` arguments, `encoding` included, as keywords.

**`Path.read_bytes()`**

   Read the current file as bytes.

**`Path.joinpath(*other)`**

   Return a new Path object with each of the *other* arguments
   joined. The following are equivalent:
   >>> Path(...).joinpath('child').joinpath('grandchild')
   >>> Path(...).joinpath('child', 'grandchild')
   >>> Path(...) / 'child' / 'grandchild'

   Changed in version 3.10
      Prior to 3.10, `joinpath` was undocumented and accepted
      exactly one parameter.

The `zipp` project provides backports
of the latest path object functionality to older Pythons. Use
`zipp.Path` in place of `zipfile.Path` for early access to
changes.

---
Source: Python documentation, https://docs.python.org/3/library/zipfile.html. Licence: PSF License 2, examples 0BSD.
