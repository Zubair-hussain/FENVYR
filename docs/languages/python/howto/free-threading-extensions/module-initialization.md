# C API extension support for free threading: Module Initialization

Extension modules need to explicitly indicate that they support running with
the GIL disabled; otherwise importing the extension will raise a warning and
enable the GIL at runtime.

There are two ways to indicate that an extension module supports running with
the GIL disabled depending on whether the extension uses multi-phase or
single-phase initialization.

### Multi-Phase Initialization

Extensions that use `multi-phase initialization`
(functions like `PyModuleDef_Init`,
`PyModExport_*` export hook,
`PyModule_FromSlotsAndSpec`) should add a
`Py_mod_gil` slot in the module definition.
If your extension supports older versions of CPython,
you should guard the slot with a `PY_VERSION_HEX` check.

```python
static struct PyModuleDef_Slot module_slots[] = {
    ...
#if PY_VERSION_HEX >= 0x030D0000
    {Py_mod_gil, Py_MOD_GIL_NOT_USED},
#endif
    {0, NULL}
};
```

### Single-Phase Initialization

Extensions that use legacy `single-phase initialization`
(that is, `PyModule_Create`) should call `PyUnstable_Module_SetGIL` to
indicate that they support running with the GIL disabled.  The function is
only defined in the free-threaded build, so you should guard the call with
`#ifdef Py_GIL_DISABLED` to avoid compilation errors in the regular build.

```python
static struct PyModuleDef moduledef = {
    PyModuleDef_HEAD_INIT,
    ...
};

PyMODINIT_FUNC
PyInit_mymodule(void)
{
    PyObject *m = PyModule_Create(&moduledef);
    if (m == NULL) {
        return NULL;
    }
#ifdef Py_GIL_DISABLED
    PyUnstable_Module_SetGIL(m, Py_MOD_GIL_NOT_USED);
#endif
    return m;
}
```

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-extensions.html. Licence: PSF License 2, examples 0BSD.
