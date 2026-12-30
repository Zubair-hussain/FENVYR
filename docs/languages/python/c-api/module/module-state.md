# Module Objects: Module state

Extension modules can have *module state* -- a
piece of memory that is allocated on module creation,
and freed when the module object is deallocated.
The module state is specified using `dedicated slots`.

A typical use of module state is storing an exception type -- or indeed *any*
type object defined by the module --

Unlike the module's Python attributes, Python code cannot replace or delete
data stored in module state.

Keeping per-module information in attributes and module state, rather than in
static globals, makes module objects *isolated* and safer for use in
multiple sub-interpreters.
It also helps Python do an orderly clean-up when it shuts down.

Extensions that keep references to Python objects as part of module state must
implement `Py_mod_state_traverse` and `Py_mod_state_clear`
functions to avoid reference leaks.

To retrieve the state from a given module, use the following functions:

**`void* PyModule_GetState(PyObject *module)`**

   Return the "state" of the module, that is, a pointer to the block of memory
   allocated at module creation time, or `NULL`.  See
   `Py_mod_state_size`.

   On error, return `NULL` with an exception set.
   Use `PyErr_Occurred` to tell this case apart from missing
   module state.

**`int PyModule_GetStateSize(PyObject *module, Py_ssize_t *result)`**

   Set *\*result* to the size of *module*'s state, as specified
   using `Py_mod_state_size` (or `PyModuleDef.m_size`),
   and return 0.

   On error, set *\*result* to -1, and return -1 with an exception set.

   New in version 3.15

### Slots for defining module state

The following `slot IDs`  are available for
defining the module state.

**`Py_mod_state_size`**

   `Slot ID` for the size of the module state,
   in bytes.

   Setting the value to a non-negative value means that the module can be
   re-initialized and specifies the additional amount of memory it requires
   for its state.

   See `3121` for more details.

   Use `PyModule_GetStateSize` to retrieve the size of a given module.

   New in version 3.15

      Use `PyModuleDef.m_size` instead to support previous versions.

**`Py_mod_state_traverse`**

   `Slot ID` for a traversal function to call
   during GC traversal of the module object.

   The signature of the function, and meanings of the arguments,
   is similar as for `PyTypeObject.tp_traverse`:

   **`int traverse_module_state(PyObject *module, visitproc visit, void *arg)`**

   This function is not called if the module state was requested but is not
   allocated yet. This is the case immediately after the module is created
   and before the module is executed (`Py_mod_exec` function). More
   precisely, this function is not called if the state size
   (`Py_mod_state_size`) is greater than 0 and the module state
   (as returned by `PyModule_GetState`) is `NULL`.

   New in version 3.15

      Use `PyModuleDef.m_traverse` instead to support previous versions.

**`Py_mod_state_clear`**

   `Slot ID` for a clear function to call
   during GC clearing of the module object.

   The signature of the function is:

   **`int clear_module_state(PyObject* module)`**

   This function is not called if the module state was requested but is not
   allocated yet. This is the case immediately after the module is created
   and before the module is executed (`Py_mod_exec` function). More
   precisely, this function is not called if the state size
   (`Py_mod_state_size`) is greater than 0 and the module state
   (as returned by `PyModule_GetState`) is `NULL`.

   Like `PyTypeObject.tp_clear`, this function is not *always*
   called before a module is deallocated. For example, when reference
   counting is enough to determine that an object is no longer used,
   the cyclic garbage collector is not involved and
   the `Py_mod_state_free` function is called directly.

   New in version 3.15

      Use `PyModuleDef.m_clear` instead to support previous versions.

**`Py_mod_state_free`**

   `Slot ID` for a function to call during
   deallocation of the module object.

   The signature of the function is:

   **`int free_module_state(PyObject* module)`**

   This function is not called if the module state was requested but is not
   allocated yet. This is the case immediately after the module is created
   and before the module is executed (`Py_mod_exec` function). More
   precisely, this function is not called if the state size
   (`Py_mod_state_size`) is greater than 0 and the module state
   (as returned by `PyModule_GetState`) is `NULL`.

   New in version 3.15

      Use `PyModuleDef.m_free` instead to support previous versions.

### Module token

Each module may have an associated *token*: a pointer-sized value intended to
identify of the module state's memory layout.
This means that if you have a module object, but you are not sure if it
“belongs” to your extension, you can check using code like this:

```c
PyObject *module = <the module in question>;

void *module_token;
if (PyModule_GetToken(module, &module_token) < 0) {
    return NULL;
}
if (module_token != your_token) {
    PyErr_SetString(PyExc_ValueError, "unexpected module");
    return NULL;
}

// This module's state has the expected memory layout; it's safe to cast
struct my_state *state = (struct my_state*)PyModule_GetState(module);
```

A module's token -- and the *your_token* value to use in the above code -- is:

- For modules created with `PyModuleDef`: the address of that
  `PyModuleDef`;
- For modules defined with the `Py_mod_token` slot: the value
  of that slot;
- For modules created from an `PyModExport_*`
  `export hook`: the slots array that the export
  hook returned (unless overridden with `Py_mod_token`).

**`Py_mod_token`**

   `Slot ID` for the module token.

   If you use this slot to set the module token (rather than rely on the
   default), you must ensure that:

   * The pointer outlives the class, so it's not reused for something else
     while the class exists.
   * It "belongs" to the extension module where the class lives, so it will not
     clash with other extensions.
   * If the token points to a `PyModuleDef` struct, the module should
     behave as if it was created from that `PyModuleDef`.
     In particular, the module state must have matching layout and semantics.

   Modules created from `PyModuleDef` always use the address of
   the `PyModuleDef` as the token.
   This means that `Py_mod_token` cannot be used in
   `PyModuleDef.m_slots`.

   New in version 3.15

**`int PyModule_GetToken(PyObject *module, void** result)`**

   Set *\*result* to the module token for *module* and return 0.

   On error, set *\*result* to NULL, and return -1 with an exception set.

   New in version 3.15

See also `PyType_GetModuleByToken`.

---
Source: Python documentation, https://docs.python.org/3/c-api/module.html. Licence: PSF License 2, examples 0BSD.
