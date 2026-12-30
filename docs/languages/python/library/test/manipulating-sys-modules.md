# test --- Regression tests package for Python: Manipulating sys.modules

**`unload(name)`**

   Remove the module named *name* from `sys.modules`.

**`forget(modname)`**

   Remove the module named *modname* from `sys.modules` and delete any
   byte-compiled files of the module.

**`modules_setup()`**

   Return a tuple containing a copy of `sys.modules`.

**`modules_cleanup(oldmodules)`**

   Remove modules except for *oldmodules* and `encodings` from `sys.modules`
   in order to preserve the internal cache.

**`isolated_modules()`**

   A context manager that makes a copy of `sys.modules` on entry and restores
   it on exit.

**`CleanImport(*module_names, usefrozen=False)`**

   A context manager to force imports to return new module references.  This
   is useful for testing module-level behaviors, such as the emission of a
   `DeprecationWarning` on import.

   When created, this makes a copy of `sys.modules` and removes names from
   *module_names* from the original. On exit, the original module references are
   restored.

   If *usefrozen* is False (the default) then the frozen importer is
   disabled (except for essential modules like `importlib._bootstrap`).

   Example usage:

```python
with CleanImport('foo'):
      importlib.import_module('foo')  # New reference.
```

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
