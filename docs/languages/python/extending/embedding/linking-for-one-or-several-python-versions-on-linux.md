# Embedding Python in Another Application: Linking for one or several Python versions on Linux

The flags obtained from `pythonX.Y-config --ldflags --embed` link the
application against one minor version of Python.
If that Python was built as a shared library, the executable records a
dependency on the versioned library, such as `libpython3.12.so.1.0`,
and expected that specific minor version at runtime.
This is the recommended setup for most host (embedding) applications.
Build the application for each Python version that it supports,
or distribute it together with the Python that it was built with.

Using the `Limited API` does not change this.
Defining `Py_LIMITED_API` restricts your source code to API that is
compatible across minor versions, but the library dependency is recorded when
linking, so the executable still requires `libpython3.12.so.1.0`.

A binary that needs to run with several minor Python versions must use only
the Limited API and must *also* avoid the versioned dependency.

**Warning:**

   Host applications that use the `Limited API`
   must be aware of the following limitations:

   * It can only initialize Python with `Py_Initialize` or
     `Py_InitializeEx`, which set Python up much like the
     `python` command does.
     They honor `PYTHONHOME` and `PYTHONPATH`, add the
     `user site-packages directory` to
     `sys.path`, and terminate the process if initialization fails.
     They set `sys.executable` to the `python3` program found
     on `PATH`, which can belong to a different Python installation
     than the library that was loaded.
     The functions that accept an
     `isolated configuration`,
     `Py_InitializeFromConfig` and
     `Py_InitializeFromInitConfig`, are not part of the Limited API.
   * The Python that gets loaded is only known at run-time.
     Checking that it is suitable is up to the application.
     An incompatible Python, such as a too-old or too-new version,
     is not rejected automatically.
   * The Stable ABI keeps functions available in later versions, but it does
     not guarantee identical behavior.
     The default configuration and the way `sys.path` is computed can
     change between Python versions, and between installations of the same
     version.
     Test the application with every Python version and installation that it
     is meant to support.
     See also `limited-api-caveats`.

A Python built with `--enable-shared` and without
library.
When the dynamic loader loads this library, it also loads the versioned
library that it was built with, and symbols looked up through
`libpython3.so` are found in the versioned library.
An application can therefore load `libpython3.so` with
`dlopen(3)` and look up each function that it uses with
`dlsym(3)`.

This only works at run time.
When linking an executable, the linker does not use the dependencies of a
library to resolve symbols, and `libpython3.so` defines no Python
symbols of its own, so linking with `-lpython3` fails with
`undefined reference` errors.

For example, with Python 3.12 as the oldest supported version:

```python
#define Py_LIMITED_API 0x030c0000  /* Limited API 3.12 */
#include <Python.h>
#include <dlfcn.h>
#include <stdio.h>

/* The API this application uses, declared as in Python.h.
   Everything is reached through these pointers. */
static struct {
    const unsigned long *Version;
    const char *(*GetVersion)(void);
    void (*InitializeEx)(int);
    int (*FinalizeEx)(void);
} py;

#define LOAD(lib, pointer, name) \
    ((*(void **)&(pointer) = dlsym(lib, name)) != NULL)

int
main(int argc, char *argv[])
{
    /* For brevity, the path comes from the command line.  A real
       application reads it from its own configuration. */
    if (argc != 2 || argv[1][0] != '/') {
        fprintf(stderr, "usage: %s /absolute/path/to/libpython3.so\n",
                argv[0]);
        return 2;
    }
    /* RTLD_GLOBAL is required: it lets the extension modules that
       Python imports find Python's symbols. */
    void *lib = dlopen(argv[1], RTLD_NOW | RTLD_GLOBAL);
    if (lib == NULL) {
        fprintf(stderr, "Python is not available: %s\n", dlerror());
        return 1;
    }
    if (!LOAD(lib, py.Version, "Py_Version")
        || !LOAD(lib, py.GetVersion, "Py_GetVersion")
        || !LOAD(lib, py.InitializeEx, "Py_InitializeEx")
        || !LOAD(lib, py.FinalizeEx, "Py_FinalizeEx"))
    {
        fprintf(stderr, "Unsupported Python: %s\n", dlerror());
        return 1;
    }
    if (*py.Version < Py_LIMITED_API) {
        fprintf(stderr, "Python %s is older than 3.12\n", py.GetVersion());
        return 1;
    }

    py.InitializeEx(0);
    printf("Loaded Python %s\n", py.GetVersion());
    return py.FinalizeEx() < 0 ? 120 : 0;
}
```

Compile the program with Python's headers, but without the output of
`--ldflags`:

```shell-session
$ gcc $(/opt/bin/python3.12-config --includes) -o myapp myapp.c
$ ./myapp /usr/local/lib/libpython3.so
Loaded Python 3.14.10 (main, Nov  5 2026, 09:47:10) [GCC 14.2.0]
```

No Python library is passed to the linker, so the executable does not depend
on one.
You can check this with `readelf`:

```shell-session
$ readelf -d myapp | grep NEEDED
 0x0000000000000001 (NEEDED)             Shared library: [libc.so.6]
```

For the same reason, Python functions can only be called through such
pointers.
This includes the functions that macros in `Python.h` expand to:
for example, call `Py_DecRef` through a pointer instead of using
`Py_DECREF`.

* The path passed to `dlopen()` selects the code that runs in your process.
  It should come from a trusted source and name a file that only trusted
  users can replace.
* Use an absolute path.
  The dynamic loader looks for a name without a slash in its usual search
  path, such as `LD_LIBRARY_PATH` and the system library directories.
  It looks for the versioned library that `libpython3.so` depends on in
  the same way, and not next to `libpython3.so`.
  To choose the exact file, pass the absolute path of the versioned library
  to `dlopen()` instead.
* `RTLD_GLOBAL` is required.
  Extension modules are generally not linked against a Python library,
  so Python can only import them if its symbols are visible globally.

Some applications are instead linked against a versioned library as described
`above`, and the dependency recorded in the executable is
then renamed to `libpython3.so`, for example with `patchelf`.

**Warning:**

   Renaming the dependency this way is unsupported.
   Nothing checks that such an executable only uses the Stable ABI, and it
   can contain copies of Python data, such as `PyLong_Type`, whose size
   differs between Python versions.

---
Source: Python documentation, https://docs.python.org/3/extending/embedding.html. Licence: PSF License 2, examples 0BSD.
