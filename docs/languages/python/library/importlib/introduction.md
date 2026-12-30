# importlib --- The implementation of import: Introduction

The purpose of the `importlib` package is three-fold.

One is to provide the
implementation of the `import` statement (and thus, by extension, the
`__import__` function) in Python source code. This provides an
implementation of `import` which is portable to any Python
interpreter. This also provides an implementation which is easier to
comprehend than one implemented in a programming language other than Python.

Two, the components to implement `import` are exposed in this
package, making it easier for users to create their own custom objects (known
generically as an `importer`) to participate in the import process.

Three, the package contains modules exposing additional functionality for
managing aspects of Python packages:

* `importlib.metadata` presents access to metadata from third-party
  distributions.
* `importlib.resources` provides routines for accessing non-code
  "resources" from Python packages.

**See also:**

    `import`
        The language reference for the `import` statement.

    [Packages specification](https://www.python.org/doc/essays/packages/)
        Original specification of packages. Some semantics have changed since
        the writing of this document (e.g. redirecting based on `None`
        in `sys.modules`).

    The `.__import__` function
        The `import` statement is syntactic sugar for this function.

    `sys-path-init`
        The initialization of `sys.path`.

    `235`
        Import on Case-Insensitive Platforms

    `263`
        Defining Python Source Code Encodings

    `302`
        New Import Hooks

    `328`
        Imports: Multi-Line and Absolute/Relative

    `366`
        Main module explicit relative imports

    `420`
        Implicit namespace packages

    `451`
        A ModuleSpec Type for the Import System

    `488`
        Elimination of PYO files

    `489`
        Multi-phase extension module initialization

    `552`
        Deterministic pycs

    `3120`
        Using UTF-8 as the Default Source Encoding

    `3147`
        PYC Repository Directories

---
Source: Python documentation, https://docs.python.org/3/library/importlib.html. Licence: PSF License 2, examples 0BSD.
