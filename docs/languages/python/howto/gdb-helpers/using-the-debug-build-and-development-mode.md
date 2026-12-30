# Debugging C API extensions and CPython internals with GDB: Using the Debug build and Development mode

For easier debugging, you might want to:

- Use a `debug build` of Python. (When building from source,
  use `configure --with-pydebug`. On Linux distros, install and run a package
  like `python-debug` or `python-dbg`, if available.)
- Use the runtime `development mode` (`-X dev`).

Both enable extra assertions and disable some optimizations.
Sometimes this hides the bug you are trying to find, but in most cases they
make the process easier.

---
Source: Python documentation, https://docs.python.org/3/howto/gdb_helpers.html. Licence: PSF License 2, examples 0BSD.
