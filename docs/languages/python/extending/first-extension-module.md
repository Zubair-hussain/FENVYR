# Your first C API extension module

This tutorial will take you through creating a simple
Python extension module written in C or C++.

We will use the low-level Python C API directly.
For easier ways to create extension modules, see
the `recommended third party tools`.

The tutorial assumes basic knowledge about Python: you should be able to
define functions in Python code before starting to write them in C.
See `tutorial-index` for an introduction to Python itself.

The tutorial should be approachable for anyone who can write a basic C library.
While we will mention several concepts that a C beginner would not be expected
to know, like `static` functions or linkage declarations, understanding these
is not necessary for success.

We will focus on giving you a "feel" of what Python's C API is like.
It will not teach you important concepts, like error handling
and reference counting, which are covered in later chapters.

We will assume that you use a Unix-like system (including macOS and
Linux), or Windows.
On other systems, you might need to adjust some details -- for example,
a system command name.

You need to have a suitable C compiler and Python development headers installed.
On Linux, headers are often in a package like `python3-dev`
or `python3-devel`.

You need to be able to install Python packages.
This tutorial uses [pip](https://pip.pypa.io/) (`pip install`), but you
can substitute any tool that can build and install `pyproject.toml`-based
projects, like [uv](https://docs.astral.sh/uv/) (`uv pip install`).
Preferably, have a `virtual environment` activated.

**Note:**

   This tutorial uses APIs that were added in CPython 3.15.
   To create an extension that's compatible with earlier versions of CPython,
   please follow an earlier version of this documentation.

   This tutorial uses C syntax added in C11 and C++20.
   If your extension needs to be compatible with earlier standards,
   please follow tutorials in documentation for Python 3.14 or below.

---
Source: Python documentation, https://docs.python.org/3/extending/first-extension-module.html. Licence: PSF License 2, examples 0BSD.
