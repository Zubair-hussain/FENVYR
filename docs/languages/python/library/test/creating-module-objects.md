# test --- Regression tests package for Python: Creating module objects

**`create_module(name, loader=None, *, ispkg=False)`**

   Create a new, empty `module` or `package` and return it.

   *name*, *loader* and *ispkg* (as `is_package`) are passed to
   `importlib.machinery.ModuleSpec`.

**`add_module(spec, *, parents=True)`**

   Create a `module` from a name or spec and add it to `sys.modules`.

   If *parents* is `True`, create any missing parent modules.

   Return the new module.

**`add_package(spec, *, parents=True)`**

   Create a `package` from a name or spec and add it to `sys.modules`.

   If *parents* is `True`, create any missing parent modules.

   Return the new package.

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
