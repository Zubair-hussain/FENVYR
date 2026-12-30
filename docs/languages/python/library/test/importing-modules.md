# test --- Regression tests package for Python: Importing modules

**`import_module(name, deprecated=False, *, required_on=())`**

   This function imports and returns the named module. Unlike a normal
   import, this function raises `unittest.SkipTest` if the module
   cannot be imported.

   Module and package deprecation messages are suppressed during this import
   if *deprecated* is `True`.  If a module is required on a platform but
   optional for others, set *required_on* to an iterable of platform prefixes
   which will be compared against `sys.platform`.

   If called at the top level, sets label "requires\_\ *name*" on the module.

   New in version 3.1

**`import_fresh_module(name, fresh=(), blocked=(), *, deprecated=False, usefrozen=False)`**

   This function imports and returns a fresh copy of the named Python module
   by removing the named module from `sys.modules` before doing the import.
   Note that unlike `reload`, the original module is not
   affected by this operation.

   *fresh* is an iterable of additional module names that are also removed
   from the `sys.modules` cache before doing the import.

   *blocked* is an iterable of module names that are replaced with `None`
   in the module cache during the import to ensure that attempts to import
   them raise `ImportError`.

   The named module and any modules named in the *fresh* and *blocked*
   parameters are saved before starting the import and then reinserted into
   `sys.modules` when the fresh import is complete.

   Module and package deprecation messages are suppressed during this import
   if *deprecated* is `True`.

   If *usefrozen* is False (the default) then the frozen importer is
   disabled (except for essential modules like `importlib._bootstrap`).

   This function will raise `ImportError` if the named module cannot be
   imported.

   Example use:

```python
# Get copies of the warnings module for testing without affecting the
# version being used by the rest of the test suite. One copy uses the
# C implementation, the other is forced to use the pure Python fallback
# implementation
py_warnings = import_fresh_module('warnings', blocked=['_warnings'])
c_warnings = import_fresh_module('warnings', fresh=['_warnings'])
```

   New in version 3.1

**`ensure_module_imported(name, *, clearnone=True)`**

   Import and return the named module.

   If the module is already imported, this is returned. Otherwise, import
   the module and return it. If the module is not found a new, empty module
   will be created.

   If *clearnone* is `True`, this will first remove any `None` values that
   would block the import.

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
