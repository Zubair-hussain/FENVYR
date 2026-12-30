# Building C and C++ Extensions on Windows: A Cookbook Approach

There are two approaches to building extension modules on Windows, just as there
are on Unix: use the `setuptools` package to control the build process, or
do things manually.  The setuptools approach works well for most extensions;
documentation on using `setuptools` to build and package extension modules
is available in `setuptools-index`.  If you find you really need to do
things manually, it may be instructive to study the project file for the
`winsound` standard library module.

---
Source: Python documentation, https://docs.python.org/3/extending/windows.html. Licence: PSF License 2, examples 0BSD.
