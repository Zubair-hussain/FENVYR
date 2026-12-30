# test --- Regression tests package for Python: Manipulating sys.path

**`DirsOnSysPath(*paths)`**

   A context manager to temporarily add directories to `sys.path`.

   This makes a copy of `sys.path`, appends any directories given
   as positional arguments, then reverts `sys.path` to the copied
   settings when the context ends.

   Note that *all* `sys.path` modifications in the body of the
   context manager, including replacement of the object,
   will be reverted at the end of the block.

**`ready_to_import(name=None, source="")`**

   A context manager that will create a new Python module *name* with *source*
   source code in a temporary directory and inserts this directory at the start
   of `sys.path`. The context manager yields a tuple with the name and the path
   to the script in the temporary directory.

   If the name matches an existing module, this will be cleared from `sys.modules`
   on entry and restored on exit.

   If no name is given, the module will be named "spam".

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
