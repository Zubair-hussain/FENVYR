# test --- Regression tests package for Python: Manipulating internals

**`make_legacy_pyc(source, allow_compile=False)`**

   Move a `3147`/`488` pyc file to its legacy pyc location and return the file
   system path to the legacy pyc file.  The *source* value is the file system
   path to the source file.  It does not need to exist, however the PEP
   3147/488 pyc file must exist or *allow_compile* must be set.

   If *allow_compile* is `True` this will create a .pyc file if it does not exist.

**`frozen_modules(enabled=True)`**

   A context manager that forces frozen modules to be used or excluded.

   If *enabled* is `True` frozen modules are used, otherwise they are excluded.

   This only applies to modules that have not yet been imported. Some essential
   modules will always be imported frozen.

**`multi_interp_extensions_check(enabled=True)`**

   A context manager that forces (if *enabled* is `True`) or prevents legacy (single-phase init)
   modules from being allowed in subinterpreters.

   This only applies to modules that haven't been imported yet.
   It overrides the `PyInterpreterConfig.check_multi_interp_extensions`
   setting.

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
