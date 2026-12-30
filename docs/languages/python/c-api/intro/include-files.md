# Introduction: Include Files

All function, type and macro definitions needed to use the Python/C API are
included in your code by the following line:

```python
#define PY_SSIZE_T_CLEAN
#include <Python.h>
```

This implies inclusion of the following standard headers: `<stdio.h>`,
`<string.h>`, `<errno.h>`, `<limits.h>`, `<assert.h>` and `<stdlib.h>`
(if available).

**Note:**

   Since Python may define some pre-processor definitions which affect the standard
   headers on some systems, you *must* include `Python.h` before any standard
   headers are included.

   It is recommended to always define `PY_SSIZE_T_CLEAN` before including
   `Python.h`.  See `arg-parsing` for a description of this macro.

All user visible names defined by Python.h (except those defined by the included
standard headers) have one of the prefixes `Py` or `_Py`.  Names beginning
with `_Py` are for internal use by the Python implementation and should not be
used by extension writers. Structure member names do not have a reserved prefix.

**Note:**

   User code should never define names that begin with `Py` or `_Py`. This
   confuses the reader, and jeopardizes the portability of the user code to
   future Python versions, which may define additional names beginning with one
   of these prefixes.

The header files are typically installed with Python.  On Unix, these  are
located in the directories `{prefix}/include/pythonversion/` and
`{exec_prefix}/include/pythonversion/`, where `prefix` and
`configure` script and *version* is
`'%d.%d' % sys.version_info[:2]`.  On Windows, the headers are installed
in `{prefix}/include`, where `prefix` is the installation
directory specified to the installer.

To include the headers, place both directories (if different) on your compiler's
search path for includes.  Do *not* place the parent directories on the search
path and then use `#include <pythonX.Y/Python.h>`; this will break on
multi-platform builds since the platform independent headers under

C++ users should note that although the API is defined entirely using C, the
header files properly declare the entry points to be `extern "C"`. As a result,
there is no need to do anything special to use the API from C++.

### System includes

   `Python.h` includes several standard header files.
   C extensions should include the standard headers that they use,
   and should not rely on these implicit includes.
   The implicit includes are:

   * `<assert.h>`
   * `<intrin.h>` (on Windows)
   * `<inttypes.h>`
   * `<limits.h>`
   * `<math.h>`
   * `<stdarg.h>`
   * `<string.h>`
   * `<wchar.h>`
   * `<sys/types.h>` (if present)

   The following are included for backwards compatibility, unless using
   `Limited API` 3.13 or newer:

   * `<ctype.h>`
   * `<unistd.h>` (on POSIX)

   The following are included for backwards compatibility, unless using
   `Limited API` 3.11 or newer:

   * `<errno.h>`
   * `<stdio.h>`
   * `<stdlib.h>`

---
Source: Python documentation, https://docs.python.org/3/c-api/intro.html. Licence: PSF License 2, examples 0BSD.
