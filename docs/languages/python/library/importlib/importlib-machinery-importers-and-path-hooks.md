# importlib --- The implementation of import: importlib.machinery -- Importers and path hooks

**`importlib.machinery`**

**Source code:** `Lib/importlib/machinery.py`

--------------

This module contains the various objects that help `import`
find and load modules.

**`SOURCE_SUFFIXES`**

   A list of strings representing the recognized file suffixes for source
   modules.

   New in version 3.3

**`DEBUG_BYTECODE_SUFFIXES`**

   A list of strings representing the file suffixes for non-optimized bytecode
   modules.

   New in version 3.3

   Deprecated since version 3.5
      Use `BYTECODE_SUFFIXES` instead.

**`OPTIMIZED_BYTECODE_SUFFIXES`**

   A list of strings representing the file suffixes for optimized bytecode
   modules.

   New in version 3.3

   Deprecated since version 3.5
      Use `BYTECODE_SUFFIXES` instead.

**`BYTECODE_SUFFIXES`**

   A list of strings representing the recognized file suffixes for bytecode
   modules (including the leading dot).

   New in version 3.3

   Changed in version 3.5
      The value is no longer dependent on `__debug__`.

**`EXTENSION_SUFFIXES`**

   A list of strings representing the recognized file suffixes for
   extension modules.

   New in version 3.3

**`all_suffixes()`**

   Returns a combined list of strings representing all file suffixes for
   modules recognized by the standard import machinery. This is a
   helper for code which simply needs to know if a filesystem path
   potentially refers to a module without needing any details on the kind
   of module (for example, `inspect.getmodulename`).

   New in version 3.3

**`BuiltinImporter`**

    An `importer` for built-in modules. All known built-in modules are
    listed in `sys.builtin_module_names`. This class implements the
    `importlib.abc.MetaPathFinder` and
    `importlib.abc.InspectLoader` ABCs.

    Only class methods are defined by this class to alleviate the need for
    instantiation.

    Changed in version 3.5
       As part of `489`, the builtin importer now implements
       `Loader.create_module`
       and `Loader.exec_module`

**`FrozenImporter`**

    An `importer` for frozen modules. This class implements the
    `importlib.abc.MetaPathFinder` and
    `importlib.abc.InspectLoader` ABCs.

    Only class methods are defined by this class to alleviate the need for
    instantiation.

    Changed in version 3.4
       Gained `importlib.abc.Loader.create_module` and
       `importlib.abc.Loader.exec_module`
       methods.

**`WindowsRegistryFinder`**

   `Finder` for modules declared in the Windows registry.  This class
   implements the `importlib.abc.MetaPathFinder` ABC.

   Only class methods are defined by this class to alleviate the need for
   instantiation.

   New in version 3.3

   Deprecated since version 3.6
      Use `site` configuration instead. Future versions of Python may
      not enable this finder by default.

**`PathFinder`**

   A `Finder` for `sys.path` and package `__path__` attributes.
   This class implements the `importlib.abc.MetaPathFinder` ABC.

   Only class methods are defined by this class to alleviate the need for
   instantiation.

   **`find_spec(fullname, path=None, target=None)`**

      Class method that attempts to find a `spec`
      for the module specified by *fullname* on `sys.path` or, if
      defined, on *path*. For each path entry that is searched,
      `sys.path_importer_cache` is checked. If a non-false object
      is found then it is used as the `path entry finder` to look
      for the module being searched for. If no entry is found in
      `sys.path_importer_cache`, then `sys.path_hooks` is
      searched for a finder for the path entry and, if found, is stored
      in `sys.path_importer_cache` along with being queried about
      the module. If no finder is ever found then `None` is both
      stored in the cache and returned.

      New in version 3.4

      Changed in version 3.5
         If the current working directory -- represented by an empty string --
         is no longer valid then `None` is returned but no value is cached
         in `sys.path_importer_cache`.

   **`invalidate_caches()`**

      Calls `importlib.abc.PathEntryFinder.invalidate_caches` on all
      finders stored in `sys.path_importer_cache` that define the method.
      Otherwise entries in `sys.path_importer_cache` set to `None` are
      deleted.

      Changed in version 3.7
         Entries of `None` in `sys.path_importer_cache` are deleted.

   Changed in version 3.4
      Calls objects in `sys.path_hooks` with the current working
      directory for `''` (i.e. the empty string).

**`FileFinder(path, *loader_details)`**

   A concrete implementation of `importlib.abc.PathEntryFinder` which
   caches results from the file system.

   The *path* argument is the directory for which the finder is in charge of
   searching.

   The *loader_details* argument is a variable number of 2-item tuples each
   containing a loader and a sequence of file suffixes the loader recognizes.
   The loaders are expected to be callables which accept two arguments of
   the module's name and the path to the file found.

   The finder will cache the directory contents as necessary, making stat calls
   for each module search to verify the cache is not outdated. Because cache
   staleness relies upon the granularity of the operating system's state
   information of the file system, there is a potential race condition of
   searching for a module, creating a new file, and then searching for the
   module the new file represents. If the operations happen fast enough to fit
   within the granularity of stat calls, then the module search will fail. To
   prevent this from happening, when you create a module dynamically, make sure
   to call `importlib.invalidate_caches`.

   New in version 3.3

   **`path`**

      The path the finder will search in.

   **`find_spec(fullname, target=None)`**

      Attempt to find the spec to handle *fullname* within `path`.

      New in version 3.4

   **`invalidate_caches()`**

      Clear out the internal cache.

   **`path_hook(*loader_details)`**

      A class method which returns a closure for use on `sys.path_hooks`.
      An instance of `FileFinder` is returned by the closure using the
      path argument given to the closure directly and *loader_details*
      indirectly.

      If the argument to the closure is not an existing directory,
      `ImportError` is raised.

**`NamespacePath(name, path, path_finder)`**

   Represents a `namespace package`'s path (`module.__path__`).

   When its `__path__` value is accessed it will be recomputed if necessary.
   This keeps it in-sync with the global state (`sys.modules`).

   The *name* argument is the name of the namespace module.

   The *path* argument is the initial path value.

   The *path_finder* argument is the callable used to recompute the path value.
   The callable has the same signature as `importlib.abc.MetaPathFinder.find_spec`.

   When the parent's `module.__path__` attribute is updated, the path
   value is recomputed.

   If the parent module is missing from `sys.modules`, then
   `ModuleNotFoundError` will be raised.

   For top-level modules, the parent module's path is `sys.path`.

   **Note:**

      `PathFinder.invalidate_caches` invalidates `NamespacePath`,
      forcing the path value to be recomputed next time it is accessed.

   New in version 3.15

**`SourceFileLoader(fullname, path)`**

   A concrete implementation of `importlib.abc.SourceLoader` by
   subclassing `importlib.abc.FileLoader` and providing some concrete
   implementations of other methods.

   New in version 3.3

   Changed in version 3.15
      Removed the `load_module()` method.

   **`name`**

      The name of the module that this loader will handle.

   **`path`**

      The path to the source file.

   **`is_package(fullname)`**

      Return `True` if `path` appears to be for a package.

   **`path_stats(path)`**

      Concrete implementation of `importlib.abc.SourceLoader.path_stats`.

   **`set_data(path, data)`**

      Concrete implementation of `importlib.abc.SourceLoader.set_data`.

**`SourcelessFileLoader(fullname, path)`**

   A concrete implementation of `importlib.abc.FileLoader` which can
   import bytecode files (i.e. no source code files exist).

   Please note that direct use of bytecode files (and thus not source code
   files) inhibits your modules from being usable by all Python
   implementations or new versions of Python which change the bytecode
   format.

   New in version 3.3

   Changed in version 3.15
      Removed the `load_module()` method.

   **`name`**

      The name of the module the loader will handle.

   **`path`**

      The path to the bytecode file.

   **`is_package(fullname)`**

      Determines if the module is a package based on `path`.

   **`get_code(fullname)`**

      Returns the code object for `name` created from `path`.

   **`get_source(fullname)`**

      Returns `None` as bytecode files have no source when this loader is
      used.

**`ExtensionFileLoader(fullname, path)`**

   A concrete implementation of `importlib.abc.ExecutionLoader` for
   extension modules.

   The *fullname* argument specifies the name of the module the loader is to
   support. The *path* argument is the path to the extension module's file.

   Note that, by default, importing an extension module will fail
   in subinterpreters if it doesn't implement multi-phase init
   (see `489`), even if it would otherwise import successfully.

   New in version 3.3

   Changed in version 3.12
      Multi-phase init is now required for use in subinterpreters.

   **`name`**

      Name of the module the loader supports.

   **`path`**

      Path to the extension module.

   **`create_module(spec)`**

      Creates the module object from the given specification in accordance
      with `489`.

      New in version 3.5

   **`exec_module(module)`**

      Initializes the given module object in accordance with `489`.

      New in version 3.5

   **`is_package(fullname)`**

      Returns `True` if the file path points to a package's `__init__`
      module based on `EXTENSION_SUFFIXES`.

   **`get_code(fullname)`**

      Returns `None` as extension modules lack a code object.

   **`get_source(fullname)`**

      Returns `None` as extension modules do not have source code.

   **`get_filename(fullname)`**

      Returns `path`.

      New in version 3.4

**`NamespaceLoader(name, path, path_finder)`**

   A concrete implementation of `importlib.abc.InspectLoader` for
   namespace packages.  This is an alias for a private class and is only made
   public for introspecting the `__loader__` attribute on namespace
   packages:

```python
>>> from importlib.machinery import NamespaceLoader
>>> import my_namespace
>>> isinstance(my_namespace.__loader__, NamespaceLoader)
True
>>> import importlib.abc
>>> isinstance(my_namespace.__loader__, importlib.abc.Loader)
True
```

   New in version 3.11

**`ModuleSpec(name, loader, *, origin=None, loader_state=None, is_package=None)`**

   A specification for a module's import-system-related state.  This is
   typically exposed as the module's `module.__spec__` attribute.  Many
   of these attributes are also available directly on a module: for example,
   `module.__spec__.origin == module.__file__`.  Note, however, that
   while the *values* are usually equivalent, they can differ since there is
   no synchronization between the two objects.  For example, it is possible to
   update the module's `module.__file__` at runtime and this will not be
   automatically reflected in the module's
   `__spec__.origin`, and vice versa.

   New in version 3.4

   **`name`**

      The module's fully qualified name (see `module.__name__`).
      The `finder` should always set this attribute to a non-empty string.

   **`loader`**

      The `loader` used to load the module (see `module.__loader__`).
      The `finder` should always set this attribute.

   **`origin`**

      The location the `loader` should use to load the module
      (see `module.__file__`).
      For example, for modules loaded from a `.py` file this is the filename.
      The `finder` should always set this attribute to a meaningful value
      for the `loader` to use.  In the uncommon case that there is not one
      (like for namespace packages), it should be set to `None`.

   **`submodule_search_locations`**

      A (possibly empty) `sequence` of strings enumerating the locations
      in which a package's submodules will be found
      (see `module.__path__`). Most of the time there will only be a
      single directory in this list.

      The `finder` should set this attribute to a sequence, even an empty
      one, to indicate
      to the import system that the module is a package.  It should be set to `None` for
      non-package modules.  It is set automatically later to a special object for
      namespace packages.

   **`loader_state`**

      The `finder` may set this attribute to an object containing additional,
      module-specific data to use when loading the module.  Otherwise it should be
      set to `None`.

   **`cached`**

      The filename of a compiled version of the module's code.
      The `finder` should always set this attribute but it may be `None`
      for modules that do not need compiled code stored.

   **`parent`**

      (Read-only) The fully qualified name of the package the module is in (or the
      empty string for a top-level module).
      See `module.__package__`.
      If the module is a package then this is the same as `name`.

   **`has_location`**

      `True` if the spec's `origin` refers to a loadable location,
      `False` otherwise.  This value impacts how `origin` is interpreted
      and how the module's `module.__file__` is populated.

**`AppleFrameworkLoader(name, path)`**

   A specialization of `importlib.machinery.ExtensionFileLoader` that
   is able to load extension modules in Framework format.

   For compatibility with the iOS App Store, *all* binary modules in an iOS app
   must be dynamic libraries, contained in a framework with appropriate
   metadata, stored in the `Frameworks` folder of the packaged app. There can
   be only a single binary per framework, and there can be no executable binary
   material outside the Frameworks folder.

   To accommodate this requirement, when running on iOS, extension module
   binaries are *not* packaged as `.so` files on `sys.path`, but as
   individual standalone frameworks. To discover those frameworks, this loader
   is registered against the `.fwork` file extension, with a `.fwork`
   file acting as a placeholder in the original location of the binary on
   `sys.path`. The `.fwork` file contains the path of the actual binary in
   the `Frameworks` folder, relative to the app bundle. To allow for
   resolving a framework-packaged binary back to the original location, the
   framework is expected to contain a `.origin` file that contains the
   location of the `.fwork` file, relative to the app bundle.

   For example, consider the case of an import `from foo.bar import _whiz`,
   where `_whiz` is implemented with the binary module
   `sources/foo/bar/_whiz.abi3.so`, with `sources` being the location
   registered on `sys.path`, relative to the application bundle. This module
   *must* be distributed as
   `Frameworks/foo.bar._whiz.framework/foo.bar._whiz` (creating the framework
   name from the full import path of the module), with an `Info.plist` file
   in the `.framework` directory identifying the binary as a framework. The
   `foo.bar._whiz` module would be represented in the original location with
   a `sources/foo/bar/_whiz.abi3.fwork` marker file, containing the path
   `Frameworks/foo.bar._whiz/foo.bar._whiz`. The framework would also contain
   `Frameworks/foo.bar._whiz.framework/foo.bar._whiz.origin`, containing the
   path to the `.fwork` file.

   When a module is loaded with this loader, the `__file__` for the module
   will report as the location of the `.fwork` file. This allows code to use
   the `__file__` of a  module as an anchor for file system traversal.
   However, the spec origin will reference the location of the *actual* binary
   in the `.framework` folder.

   The Xcode project building the app is responsible for converting any `.so`
   files from wherever they exist in the `PYTHONPATH` into frameworks in the
   `Frameworks` folder (including stripping extensions from the module file,
   the addition of framework metadata, and signing the resulting framework),
   and creating the `.fwork` and `.origin` files. This will usually be done
   with a build step in the Xcode project; see the iOS documentation for
   details on how to construct this build step.

   New in version 3.13

   **`name`**

      Name of the module the loader supports.

   **`path`**

      Path to the `.fwork` file for the extension module.

---
Source: Python documentation, https://docs.python.org/3/library/importlib.html. Licence: PSF License 2, examples 0BSD.
