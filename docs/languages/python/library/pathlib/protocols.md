# pathlib --- Object-oriented filesystem paths: Protocols

**`pathlib.types`**

The `pathlib.types` module provides types for static type checking.

New in version 3.14

**`PathInfo()`**

   A `typing.Protocol` describing the
   `Path.info` attribute. Implementations may
   return cached results from their methods.

   **`exists(*, follow_symlinks=True)`**

      Return `True` if the path is an existing file or directory, or any
      other kind of file; return `False` if the path doesn't exist.

      If *follow_symlinks* is `False`, return `True` for symlinks without
      checking if their targets exist.

   **`is_dir(*, follow_symlinks=True)`**

      Return `True` if the path is a directory, or a symbolic link pointing
      to a directory; return `False` if the path is (or points to) any other
      kind of file, or if it doesn't exist.

      If *follow_symlinks* is `False`, return `True` only if the path
      is a directory (without following symlinks); return `False` if the
      path is any other kind of file, or if it doesn't exist.

   **`is_file(*, follow_symlinks=True)`**

      Return `True` if the path is a file, or a symbolic link pointing to
      a file; return `False` if the path is (or points to) a directory or
      other non-file, or if it doesn't exist.

      If *follow_symlinks* is `False`, return `True` only if the path
      is a file (without following symlinks); return `False` if the path
      is a directory or other non-file, or if it doesn't exist.

   **`is_symlink()`**

      Return `True` if the path is a symbolic link (even if broken); return
      `False` if the path is a directory or any kind of file, or if it
      doesn't exist.

---
Source: Python documentation, https://docs.python.org/3/library/pathlib.html. Licence: PSF License 2, examples 0BSD.
