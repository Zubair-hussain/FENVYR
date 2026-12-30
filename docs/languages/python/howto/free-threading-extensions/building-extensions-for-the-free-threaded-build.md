# C API extension support for free threading: Building Extensions for the Free-Threaded Build

C API extensions need to be built specifically for the free-threaded build.
The wheels, shared libraries, and binaries are indicated by a `t` suffix.

* [pypa/manylinux](https://github.com/pypa/manylinux) supports the
  free-threaded build, with the `t` suffix, such as `python3.14t`.
* [pypa/cibuildwheel](https://github.com/pypa/cibuildwheel) supports
  building wheels for the free-threaded build of Python 3.14 and newer.

### Limited C API and Stable ABI

The free-threaded build does not currently support the
`Limited C API` or the stable ABI.  If you use
[setuptools](https://setuptools.pypa.io/en/latest/setuptools.html) to build
your extension and currently set `py_limited_api=True` you can use
`py_limited_api=not sysconfig.get_config_var("Py_GIL_DISABLED")` to opt out
of the limited API when building with the free-threaded build.

**Note:**
    You will need to build separate wheels specifically for the free-threaded
    build.  If you currently use the stable ABI, you can continue to build a
    single wheel for multiple non-free-threaded Python versions.

### Windows

Due to a limitation of the official Windows installer, you will need to
manually define `Py_GIL_DISABLED=1` when building extensions from source.

**See also:**

   [Porting Extension Modules to Support Free-Threading](https://py-free-threading.github.io/porting/):
   A community-maintained porting guide for extension authors.

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-extensions.html. Licence: PSF License 2, examples 0BSD.
