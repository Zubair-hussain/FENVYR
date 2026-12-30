# importlib.metadata -- Accessing package metadata

**`importlib.metadata`**

New in version 3.8
Changed in version 3.10
   `importlib.metadata` is no longer provisional.

**Source code:** `Lib/importlib/metadata/__init__.py`

`importlib.metadata` is a library that provides access to
the metadata of an installed [Distribution Package](https://packaging.python.org/en/latest/glossary/#term-Distribution-Package),
such as its entry points
or its top-level names ([Import Package](https://packaging.python.org/en/latest/glossary/#term-Import-Package)\s, modules, if any).
Built in part on Python's import system, this library
provides the entry point and metadata APIs that were previously
exposed by the now-removed `pkg_resources` package. Along with
`importlib.resources`, it supersedes `pkg_resources`.

`importlib.metadata` operates on third-party *distribution packages*
installed into Python's `site-packages` directory via tools such as
`pip`.
Specifically, it works with distributions with discoverable
`dist-info` or `egg-info` directories,
and metadata defined by the [Core metadata specifications](https://packaging.python.org/en/latest/specifications/core-metadata/#core-metadata).

**Important:**

   These are *not* necessarily equivalent to or correspond 1:1 with
   the top-level *import package* names
   that can be imported inside Python code.
   One *distribution package* can contain multiple *import packages*
   (and single modules),
   and one top-level *import package*
   may map to multiple *distribution packages*
   if it is a namespace package.
   You can use `packages_distributions()`
   to get a mapping between them.

By default, distribution metadata can live on the file system
or in zip archives on
`sys.path`. Through an extension mechanism, the metadata can live almost
anywhere.

**See also:**

   https://importlib-metadata.readthedocs.io/
      The documentation for `importlib_metadata`, which supplies a
      backport of `importlib.metadata`.
      This includes an [API reference](https://importlib-metadata.readthedocs.io/en/latest/api.html)
      for this module's classes and functions,
      as well as a [migration guide](https://importlib-metadata.readthedocs.io/en/latest/migration.html)
      for existing users of `pkg_resources`.

---
Source: Python documentation, https://docs.python.org/3/library/importlib.metadata.html. Licence: PSF License 2, examples 0BSD.
