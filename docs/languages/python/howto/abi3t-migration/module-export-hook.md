# Migrating to Stable ABI for free threading (abi3t): Module export hook

Unless you've done this step already, your extension module defines a
`module initialization function`
named `PyInit_{<modname>}` (where `modname` is the name of your module).
You will need to port it to a `module export hook`,
`PyModExport_{<modname>}`, a feature added in CPython 3.15 in
`793`.

Your existing init function should look like this (with your own names
for `<modname>` and `<moddef>`):

```python
PyMODINIT_FUNC
PyInit_<modname>(void)
{
    return PyModuleDef_Init(&<moddef>);
}
```

If there is some code before the `return`, move it to
a `Py_mod_create` or `Py_mod_exec` slot function.
See the `PyInit documentation` for related information.

The function references a `PyModuleDef` object (`<moddef>` in the code
above).
Its definition should be similar to the following, with different values
and perhaps some fields unnamed or left out:

```python
static PyModuleDef <moddef> = {
    PyModuleDef_HEAD_INIT,
    .m_name = "my_module",
    .m_doc = "my docstring",
    .m_size = sizeof(my_state_struct),
    .m_methods = my_methods,
    .m_slots = my_slots,
    .m_traverse = my_traverse,
    .m_clear = my_clear,
    .m_free = my_free,
};
```

Remove this definition and the `PyInit` function (or put them in
an `#ifndef Py_TARGET_ABI3T` block, to retain backwards compatibility),
and replace them with the following:

```python
PyABIInfo_VAR(abi_info);

static PySlot my_slot_array[] = {
    PySlot_STATIC_DATA(Py_mod_abi, &abi_info),
    PySlot_STATIC_DATA(Py_mod_name, "my_module"),
    PySlot_STATIC_DATA(Py_mod_doc, "my docstring"),
    PySlot_SIZE(Py_mod_state_size, sizeof(my_state_struct)),
    PySlot_STATIC_DATA(Py_mod_methods, my_methods),
    PySlot_STATIC_DATA(Py_mod_slots, my_slots),
    PySlot_FUNC(Py_mod_state_traverse, my_traverse),
    PySlot_FUNC(Py_mod_state_clear, my_clear),
    PySlot_FUNC(Py_mod_state_free, my_free),
    PySlot_END
};

PyMODEXPORT_FUNC
PyModExport_<modname>(void)
{
    return my_slot_array;
}
```

Leave out any fields that were missing (except the new `Py_mod_abi`),
and substitute your own values.

See the `PySlot` and `export hook`
documentation for details on this API.

As in the example, your `PyModExport_` function should *only* return a
pointer to static data.
If you cannot avoid additional code, refer to the
`caveats in PyModExport documentation`.

**Note:**

   When building for Windows using the Setuptools_ build tool,
   removing the `PyInit_{<modname>}` function may result in the linker error
   `LINK : error LNK2001: unresolved external symbol PyInit_{<modname>}`.
   This is caused by Setuptools passing an `/EXPORT` linker flag, which
   is redundant since Python 3.15 (see `141671`).
   A workaround is to add a dummy `PyInit_{<modname>}` function
   to your code.
   Python 3.15+ will never call this function if
   `PyModExport_{<modname>}` is present, so it can always fail:

```c
// Workaround for https://github.com/pypa/distutils/issues/387
PyMODINIT_FUNC
PyInit_<modname>(void)
{
    PyErr_SetString(PyExc_SystemError,
                    "PyInit_* called for module with PyModExport_*");
    return NULL;
}
```

   (This issue is present in Setuptools 84.0.0; it might be fixed in newer
   versions.)

### Existing slots

If you have a `Py_mod_slots` slot, check the array it refers to.
It should be a `PyModuleDef_Slot` array like the following:

```python
static PyObject *create_module(PyObject *spec, PyModuleDef *def) { ... }
static int my_first_module_exec(PyObject *module) { ... }
static int my_second_module_exec(PyObject *module) { ... }

static PyModuleDef_Slot my_slots[] = {
   {Py_mod_gil, Py_MOD_GIL_NOT_USED},
   {Py_mod_multiple_interpreters, Py_MOD_PER_INTERPRETER_GIL_SUPPORTED},
   {Py_mod_create, create_module},
   {Py_mod_exec, my_first_module_exec},
   {Py_mod_exec, my_second_module_exec},
   {0, NULL}
};
```

#### `Py_mod_create`

If you have a `Py_mod_create` entry, make sure the function can be
called with `NULL` as its second argument (instead of the
`PyModuleDef`, which you are removing).
Often, this argument isn't used at all; you can check by renaming it:

```python
static PyObject *create_module(PyObject *spec, PyModuleDef *_unused) { ... }
```

If the argument is used, find a different way to pass in the data.
Commonly, the information is static and you can refer to it directly.
(If you're reusing a single function for several different modules, consider
defining several functions instead.)

#### Multiple `Py_mod_exec`

If you have *more than one* `Py_mod_exec` entry, consolidate them:
create a new function that calls the others, and replace existing slots
with it.

```python
static int my_module_exec(PyObject *module) {
   if (my_first_module_exec(module) < 0) return -1;
   if (my_second_module_exec(module) < 0) return -1;
   return 0;
}

static PyModuleDef_Slot my_slots[] = {
   ...
   /* (remove other Py_mod_exec slots) */
   ...
   {Py_mod_exec, my_module_exec},
   {0, NULL}
};
```

If the functions aren't used elsewhere, you can combine their bodies instead.

#### Merging slot arrays

Optionally, when you break compatibility with Python 3.14, you may clean up
the code by moving slots into the `PySlot` array, and converting the
definitions to `PySlot_DATA` and `PySlot_FUNC`:

```python
static PySlot my_slot_array[] = {
    ...
    PySlot_DATA(Py_mod_gil, Py_MOD_GIL_NOT_USED),
    PySlot_DATA(Py_mod_multiple_interpreters,
         Py_MOD_PER_INTERPRETER_GIL_SUPPORTED),
    PySlot_FUNC(Py_mod_create, create_module),
    PySlot_FUNC(Py_mod_exec, my_module_exec),
    PySlot_END
};
```

If you do this, delete the original `PyModuleDef_Slot` array and
its `Py_mod_slots` entry.

### Associated `PyModuleDef`

Since the new API does not use a `PyModuleDef` structure, a definition
will not be associated with the resulting module.
This changes the behavior of the following functions:

- `PyModule_GetDef`
- `PyType_GetModuleByDef`

Check your code for these.
If you do not use them, you can skip this section.

These functions are typically used for two purposes:

1. To get the definition the module was created with.
   This is no longer possible using the new API.
   Modules no longer keep a reference to the definition, so you will need to
   figure out a different way to pass the relevant data around.

2. To check if a given module object is “yours”.
   This use case is now served by `module tokens` --
   opaque pointers that identify a module.
   To use a token, declare (or reuse) a unique static variable, for example:

```python
static char my_token;
```

   and add a pointer to it in a new entry to your module's `PySlot` array:

```python
static PySlot my_slot_array[] = {
   ...
   PySlot_STATIC_DATA(Py_mod_token, &my_token),
   PySlot_END
};
```

   Then, switch from `PyModule_GetDef` calls such as:

```python
PyModuleDef *def = PyModule_GetDef(module);
```

   to `PyModule_GetToken` (which uses an output argument and may fail
   with an exception):

```python
void *token;
if (PyModule_GetToken(module, &token) < 0) {
    /* handle error */
}
```

   and from `PyType_GetModuleByDef` calls such as:

```python
PyObject *module = PyType_GetModuleByDef(type, my_def);
/* handle error; use module */
```

   to `PyType_GetModuleByToken` (which returns a strong reference):

```python
PyObject *module = PyType_GetModuleByToken(type, &my_token);
/* handle error; use module */
Py_XDECREF(module);
```

---
Source: Python documentation, https://docs.python.org/3/howto/abi3t-migration.html. Licence: PSF License 2, examples 0BSD.
