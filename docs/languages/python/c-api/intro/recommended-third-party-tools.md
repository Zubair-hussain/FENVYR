# Introduction: Recommended third party tools

The following third party tools offer both simpler and more sophisticated
approaches to creating C, C++ and Rust extensions for Python:

* [Cython](https://cython.org/)
* [cffi](https://cffi.readthedocs.io)
* [HPy](https://hpyproject.org/)
* [nanobind](https://github.com/wjakob/nanobind) (C++)
* [Numba](https://numba.pydata.org/)
* [pybind11](https://pybind11.readthedocs.io/) (C++)
* [PyO3](https://pyo3.rs/) (Rust)
* [SWIG](https://www.swig.org)

Using tools such as these can help avoid writing code that is tightly bound to
a particular version of CPython, avoid reference counting errors, and focus
more on your own code than on using the CPython API. In general, new versions
of Python can be supported by updating the tool, and your code will often use
newer and more efficient APIs automatically. Some tools also support compiling
for other implementations of Python from a single set of sources.

These projects are not supported by the same people who maintain Python, and
issues need to be raised with the projects directly. Remember to check that the
project is still maintained and supported, as the list above may become
outdated.

**See also:**

   [Python Packaging User Guide: Binary Extensions](https://packaging.python.org/guides/packaging-binary-extensions/)
      The Python Packaging User Guide not only covers several available
      tools that simplify the creation of binary extensions, but also
      discusses the various reasons why creating an extension module may be
      desirable in the first place.

---
Source: Python documentation, https://docs.python.org/3/c-api/intro.html. Licence: PSF License 2, examples 0BSD.
