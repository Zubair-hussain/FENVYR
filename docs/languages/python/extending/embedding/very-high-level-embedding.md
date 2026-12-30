# Embedding Python in Another Application: Very High Level Embedding

The simplest form of embedding Python is the use of the very high level
interface. This interface is intended to execute a Python script without needing
to interact with the application directly. This can for example be used to
perform some operation on a file.

```python
#define PY_SSIZE_T_CLEAN
#include <Python.h>

int
main(int argc, char *argv[])
{
    PyStatus status;
    PyConfig config;
    PyConfig_InitPythonConfig(&config);

    /* optional but recommended */
    status = PyConfig_SetBytesString(&config, &config.program_name, argv[0]);
    if (PyStatus_Exception(status)) {
        goto exception;
    }

    status = Py_InitializeFromConfig(&config);
    if (PyStatus_Exception(status)) {
        goto exception;
    }
    PyConfig_Clear(&config);

    PyRun_SimpleString("from time import time,ctime\n"
                       "print('Today is', ctime(time()))\n");
    if (Py_FinalizeEx() < 0) {
        exit(120);
    }
    return 0;

  exception:
     PyConfig_Clear(&config);
     Py_ExitStatusException(status);
}
```

**Note:**

   `#define PY_SSIZE_T_CLEAN` was used to indicate that `Py_ssize_t` should be
   used in some APIs instead of `int`.
   It is not necessary since Python 3.13, but we keep it here for backward compatibility.
   See `arg-parsing-string-and-buffers` for a description of this macro.

Setting `PyConfig.program_name` should be called before
`Py_InitializeFromConfig` to inform the interpreter about paths to
Python run-time libraries.  Next, the Python interpreter is initialized with
`Py_InitializeFromConfig`, followed by the execution of a hard-coded
Python script that prints the date and time.  Afterwards, the
`Py_FinalizeEx` call shuts the interpreter down, followed by the end of
the program.  In a real program, you may want to get the Python script from
another source, perhaps a text-editor routine, a file, or a database.  Getting
the Python code from a file can better be done by using the
`PyRun_SimpleFile` function, which saves you the trouble of allocating
memory space and loading the file contents.

---
Source: Python documentation, https://docs.python.org/3/extending/embedding.html. Licence: PSF License 2, examples 0BSD.
