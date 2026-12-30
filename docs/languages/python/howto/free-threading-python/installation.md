# Python support for free threading: Installation

Starting with Python 3.13, the official macOS and Windows installers
optionally support installing free-threaded Python binaries.  The installers
are available at https://www.python.org/downloads/.

For information on other platforms, see the [Installing a Free-Threaded Python](https://py-free-threading.github.io/installing-cpython/), a
community-maintained installation guide for installing free-threaded Python.

When building CPython from source, the `--disable-gil` configure option
should be used to build a free-threaded Python interpreter.

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-python.html. Licence: PSF License 2, examples 0BSD.
