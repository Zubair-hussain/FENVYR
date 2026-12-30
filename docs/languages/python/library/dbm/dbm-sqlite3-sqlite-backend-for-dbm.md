# dbm --- Interfaces to Unix "databases": dbm.sqlite3 --- SQLite backend for dbm

**`dbm.sqlite3`**

New in version 3.13

**Source code:** `Lib/dbm/sqlite3.py`

--------------

This module uses the standard library `sqlite3` module to provide an
SQLite backend for the `dbm` module.
The files created by `dbm.sqlite3` can thus be opened by `sqlite3`,
or any other SQLite browser, including the SQLite CLI.

**`open(filename, /, flag="r", mode=0o666)`**

   Open an SQLite database.

   :param filename:
      The path to the database to be opened.
   :type filename: `path-like object`

   :param str flag:

      * `'r'` (default): flag_r
      * `'w'`: flag_w
      * `'c'`: flag_c
      * `'n'`: flag_n

   :param mode:
      The Unix file access mode of the file (default: octal `0o666`),
      used only when the database has to be created.

   The returned database object behaves similar to a mutable `mapping`,
   but the `keys` method returns a list, and
   the `setdefault` method requires two arguments.
   It also supports a "closing" context manager via the `with` keyword.

   The following methods are also provided:

   **`sqlite3.close()`**

      Close the SQLite database.

   **`sqlite3.reorganize()`**

      If you have carried out a lot of deletions and would like to shrink the space
      used on disk, this method will reorganize the database; otherwise, deleted file
      space will be kept and reused as new (key, value) pairs are added.

      **Note:**
         While reorganizing, as much as two times the size of the original database is required
         in free disk space. However, be aware that this factor changes for each `dbm` submodule.

      New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/library/dbm.html. Licence: PSF License 2, examples 0BSD.
