# Python Initialization Configuration: Multi-Phase Initialization Private Provisional API

This section is a private provisional API introducing multi-phase
initialization, the core feature of `432`:

* "Core" initialization phase, "bare minimum Python":

  * Builtin types;
  * Builtin exceptions;
  * Builtin and frozen modules;
  * The `sys` module is only partially initialized
    (ex: `sys.path` doesn't exist yet).

* "Main" initialization phase, Python is fully initialized:

  * Install and configure `importlib`;
  * Apply the `Path Configuration`;
  * Install signal handlers;
  * Finish `sys` module initialization (ex: create `sys.stdout`
    and `sys.path`);
  * Enable optional features like `faulthandler` and `tracemalloc`;
  * Import the `site` module;
  * etc.

Private provisional API:

**`int PyConfig._init_main`**

   If set to `0`, `Py_InitializeFromConfig` stops at the "Core"
   initialization phase.

**`PyStatus _Py_InitializeMain(void)`**

   Move to the "Main" initialization phase, finish the Python initialization.

No module is imported during the "Core" phase and the `importlib` module is
not configured: the `Path Configuration` is only
applied during the "Main" phase. It may allow to customize Python in Python to
override or tune the `Path Configuration`, maybe
install a custom `sys.meta_path` importer or an import hook, etc.

It may become possible to calculate the `Path Configuration` in Python, after the Core phase and before the Main phase,
which is one of the `432` motivation.

The "Core" phase is not properly defined: what should be and what should
not be available at this phase is not specified yet. The API is marked
as private and provisional: the API can be modified or even be removed
anytime until a proper public API is designed.

Example running Python code between "Core" and "Main" initialization
phases:

```python
void init_python(void)
{
    PyStatus status;

    PyConfig config;
    PyConfig_InitPythonConfig(&config);
    config._init_main = 0;

    /* ... customize 'config' configuration ... */

    status = Py_InitializeFromConfig(&config);
    PyConfig_Clear(&config);
    if (PyStatus_Exception(status)) {
        Py_ExitStatusException(status);
    }

    /* Use sys.stderr because sys.stdout is only created
       by _Py_InitializeMain() */
    int res = PyRun_SimpleString(
        "import sys; "
        "print('Run Python code before _Py_InitializeMain', "
               "file=sys.stderr)");
    if (res < 0) {
        exit(1);
    }

    /* ... put more configuration code here ... */

    status = _Py_InitializeMain();
    if (PyStatus_Exception(status)) {
        Py_ExitStatusException(status);
    }
}
```

---
Source: Python documentation, https://docs.python.org/3/c-api/init_config.html. Licence: PSF License 2, examples 0BSD.
