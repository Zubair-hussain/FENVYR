# Debugging C API extensions and CPython internals with GDB: Prerequisites

You need to have:

- GDB 7 or later. (For earlier versions of GDB, see `Misc/gdbinit` in the
  sources of Python 3.11 or earlier.)
- GDB-compatible debugging information for Python and any extension you are
  debugging.
- The `python-gdb.py` extension.

The extension is built with Python, but might be distributed separately or
not at all. Below, we include tips for a few common systems as examples.
Note that even if the instructions match your system, they might be outdated.

### Setup with Python built from source

When you build CPython from source, debugging information should be available,
and the build should add a `python-gdb.py` file to the root directory of
your repository.

To activate support, you must add the directory containing `python-gdb.py`
to GDB's "auto-load-safe-path".
If you haven't done this, recent versions of GDB will print out a warning
with instructions on how to do this.

**Note:**

   If you do not see instructions for your version of GDB, put this in your
   configuration file (`~/.gdbinit` or `~/.config/gdb/gdbinit`):

```python
add-auto-load-safe-path /path/to/cpython
```

   You can also add multiple paths, separated by `:`.

### Setup for Python from a Linux distro

Most Linux systems provide debug information for the system Python
in a package called `python-debuginfo`, `python-dbg` or similar.
For example:

- Fedora:

```shell
sudo dnf install gdb
sudo dnf debuginfo-install python3
```

- Ubuntu:

```shell
sudo apt install gdb python3-dbg
```

On several recent Linux systems, GDB can download debugging symbols
automatically using *debuginfod*.
However, this will not install the `python-gdb.py` extension;
you generally do need to install the debug info package separately.

---
Source: Python documentation, https://docs.python.org/3/howto/gdb_helpers.html. Licence: PSF License 2, examples 0BSD.
