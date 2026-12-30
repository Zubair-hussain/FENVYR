# Defining extension modules

A C extension for CPython is a shared library (for example, a `.so` file
on Linux, `.pyd` DLL on Windows), which is loadable into the Python process
(for example, it is compiled with compatible compiler settings), and which
exports an `export hook` function (or an
old-style `initialization function`).

To be importable by default (that is, by
`importlib.machinery.ExtensionFileLoader`),
the shared library must be available on `sys.path`,
and must be named after the module name plus an extension listed in
`importlib.machinery.EXTENSION_SUFFIXES`.

**Note:**

   Building, packaging and distributing extension modules is best done with
   third-party tools, and is out of scope of this document.
   One suitable tool is Setuptools, whose documentation can be found at
   https://setuptools.pypa.io/en/latest/setuptools.html.

---
Source: Python documentation, https://docs.python.org/3/c-api/extension-modules.html. Licence: PSF License 2, examples 0BSD.
