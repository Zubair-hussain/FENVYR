# Migrating to Stable ABI for free threading (abi3t): Avoid build-time conditionals

Check your code for API that identifies the version of Python used to
*build* your extension.
This no longer corresponds to the Python your extension runs on, so code
that uses this information often needs changing.
The macros to check for are:

- `PY_VERSION_HEX`, `PY_MAJOR_VERSION`,
  `PY_MINOR_VERSION`:

  - to get the run-time version, use `Py_Version`;
  - to determine what C API is available, use `Py_TARGET_ABI3T`.
    This macro is set to the minimum supported version.

- `Py_GIL_DISABLED`: under `abi3t`, this macro is always defined.
  Code that works with free-threaded Python *should* also work with
  the GIL enabled (since the GIL can be enabled at run time),
  and usually *does* (unless it, for some reason, requires more than one
  `attached thread state` at one time).

---
Source: Python documentation, https://docs.python.org/3/howto/abi3t-migration.html. Licence: PSF License 2, examples 0BSD.
