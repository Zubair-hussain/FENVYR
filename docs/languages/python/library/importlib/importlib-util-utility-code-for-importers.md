# importlib --- The implementation of import: importlib.util -- Utility code for importers

**`importlib.util`**

**Source code:** `Lib/importlib/util.py`

--------------

This module contains the various objects that help in the construction of
an `importer`.

**`MAGIC_NUMBER`**

   The bytes which represent the bytecode version number. If you need help with
   loading/writing bytecode then consider `importlib.abc.SourceLoader`.

   New in version 3.4

**`cache_from_source(path, *, optimization=None)`**

   Return the `3147`/`488` path to the byte-compiled file associated
   with the source *path*.  For example, if *path* is `/foo/bar/baz.py` the return
   value would be `/foo/bar/__pycache__/baz.cpython-32.pyc` for Python 3.2.
   The `cpython-32` string comes from the current magic tag (see
   `sys.implementation.cache_tag`; if it is not
   defined then `NotImplementedError` will be raised).

   The *optimization* parameter is used to specify the optimization level of the
   bytecode file. An empty string represents no optimization, so
   `/foo/bar/baz.py` with an *optimization* of `''` will result in a
   bytecode path of `/foo/bar/__pycache__/baz.cpython-32.pyc`. `None` causes
   the interpreter's optimization level to be used. Any other value's string
   representation is used, so `/foo/bar/baz.py` with an *optimization* of
   `2` will lead to the bytecode path of
   `/foo/bar/__pycache__/baz.cpython-32.opt-2.pyc`. The string representation
   of *optimization* can only be alphanumeric, else `ValueError` is raised.

   New in version 3.4

   Changed in version 3.5
      The *optimization* parameter was added and the *debug_override* parameter
      was deprecated.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.15
      The *debug_override* parameter was removed.

**`source_from_cache(path)`**

   Given the *path* to a `3147` file name, return the associated source code
   file path.  For example, if *path* is
   `/foo/bar/__pycache__/baz.cpython-32.pyc` the returned path would be
   `/foo/bar/baz.py`.  *path* need not exist, however if it does not conform
   to `3147` or `488` format, a `ValueError` is raised. If
   `sys.implementation.cache_tag` is not defined,
   `NotImplementedError` is raised.

   New in version 3.4

   Changed in version 3.6
      Accepts a `path-like object`.

**`decode_source(source_bytes)`**

   Decode the given bytes representing source code and return it as a string
   with universal newlines (as required by
   `importlib.abc.InspectLoader.get_source`).

   New in version 3.4

**`resolve_name(name, package)`**

   Resolve a relative module name to an absolute one.

   If  **name** has no leading dots, then **name** is simply returned. This
   allows for usage such as
   `importlib.util.resolve_name('sys', __spec__.parent)` without doing a
   check to see if the **package** argument is needed.

   `ImportError` is raised if **name** is a relative module name but
   **package** is a false value (e.g. `None` or the empty string).
   `ImportError` is also raised if a relative name would escape its
   containing package (e.g. requesting `..bacon` from within the `spam`
   package).

   New in version 3.3

   Changed in version 3.9
      To improve consistency with import statements, raise
      `ImportError` instead of `ValueError` for invalid relative
      import attempts.

**`find_spec(name, package=None)`**

   Find the `spec` for a module, optionally relative to
   the specified **package** name. If the module is in `sys.modules`,
   then `sys.modules[name].__spec__` is returned (unless the spec would be
   `None` or is not set, in which case `ValueError` is raised).
   Otherwise a search using `sys.meta_path` is done. `None` is
   returned if no spec is found.

   If **name** is for a submodule (contains a dot), the parent module is
   automatically imported.

   **name** and **package** work the same as for
   `importlib.import_module`.

   New in version 3.4

   Changed in version 3.7
      Raises `ModuleNotFoundError` instead of `AttributeError` if
      **package** is in fact not a package (i.e. lacks a
      `module.__path__` attribute).

**`module_from_spec(spec)`**

   Create a new module based on **spec** and
   `spec.loader.create_module`.

   If `spec.loader.create_module`
   does not return `None`, then any pre-existing attributes will not be reset.
   Also, no `AttributeError` will be raised if triggered while accessing
   **spec** or setting an attribute on the module.

   This function is preferred over using `types.ModuleType` to create a
   new module as **spec** is used to set as many import-controlled attributes on
   the module as possible.

   New in version 3.5

**`spec_from_loader(name, loader, *, origin=None, is_package=None)`**

   A factory function for creating a `importlib.machinery.ModuleSpec`
   instance based on a loader.  The parameters have the same meaning as they do
   for ModuleSpec.  The function uses available `loader` APIs, such as
   `InspectLoader.is_package`, to fill in any missing
   information on the spec.

   New in version 3.4

**`spec_from_file_location(name, location, *, loader=None, submodule_search_locations=None)`**

   A factory function for creating a `importlib.machinery.ModuleSpec`
   instance based on the path to a file.  Missing information will be filled in
   on the spec by making use of loader APIs and by the implication that the
   module will be file-based.

   New in version 3.4

   Changed in version 3.6
      Accepts a `path-like object`.

**`source_hash(source_bytes)`**

   Return the hash of *source_bytes* as bytes. A hash-based `.pyc` file embeds
   the `source_hash` of the corresponding source file's contents in its
   header.

   New in version 3.7

**`_incompatible_extension_module_restrictions(*, disable_check)`**

   A context manager that can temporarily skip the compatibility check
   for extension modules.  By default the check is enabled and will fail
   when a single-phase init module is imported in a subinterpreter.
   It will also fail for a multi-phase init module that doesn't
   explicitly support a per-interpreter GIL, when imported
   in an interpreter with its own GIL.

   Note that this function is meant to accommodate an unusual case;
   one which is likely to eventually go away.  There's is a pretty good
   chance this is not what you were looking for.

   You can get the same effect as this function by implementing the
   basic interface of multi-phase init (`489`) and lying about
   support for multiple interpreters (or per-interpreter GIL).

   **Warning:**
      Using this function to disable the check can lead to
      unexpected behavior and even crashes.  It should only be used during
      extension module development.

   New in version 3.12

**`LazyLoader(loader)`**

   A class which postpones the execution of the loader of a module until the
   module has an attribute accessed.

   This class **only** works with loaders that define
   `importlib.abc.Loader.exec_module` as control over what module type
   is used for the module is required. For those same reasons, the loader's
   `importlib.abc.Loader.create_module` method must return `None` or a
   type for which its `__class__` attribute can be mutated along with not
   using `slots`. Finally, modules which substitute the object
   placed into `sys.modules` will not work as there is no way to properly
   replace the module references throughout the interpreter safely;
   `ValueError` is raised if such a substitution is detected.

   **Note:**
      For projects where startup time is critical, this class allows for
      potentially minimizing the cost of loading a module if it is never used.
      For projects where startup time is not essential then use of this class is
      **heavily** discouraged due to error messages created during loading being
      postponed and thus occurring out of context.

   New in version 3.5

   Changed in version 3.6
      Began calling `importlib.abc.Loader.create_module`, removing the
      compatibility warning for `importlib.machinery.BuiltinImporter` and
      `importlib.machinery.ExtensionFileLoader`.

   **`factory(loader)`**

      A class method which returns a callable that creates a lazy loader. This
      is meant to be used in situations where the loader is passed by class
      instead of by instance.

```python
suffixes = importlib.machinery.SOURCE_SUFFIXES
loader = importlib.machinery.SourceFileLoader
lazy_loader = importlib.util.LazyLoader.factory(loader)
finder = importlib.machinery.FileFinder(path, (lazy_loader, suffixes))
```

---
Source: Python documentation, https://docs.python.org/3/library/importlib.html. Licence: PSF License 2, examples 0BSD.
