# test --- Regression tests package for Python: Lazy imports

**`ensure_lazy_imports(imported_module, modules_to_block, *, additional_code=None)`**

   Test that when *imported_module* is imported, none of the modules named in *modules_to_block*
   are imported as a side effect.

   *additional_code* if given should be additional Python source code to execute before
   checking that the blocked modules still haven't been imported.

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
