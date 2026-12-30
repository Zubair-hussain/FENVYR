# Module Objects: Module definition

Modules created using the C API are typically defined using an
array of `PySlot` structs, which provides a "description" of how a
module should be created.
See `capi-slots` for more information on slots in general.

Changed in version 3.15

   Previously, a `PyModuleDef` struct was necessary to define modules.
   The older way of defining modules is still available: consult either the
   `pymoduledef` section or earlier versions of this documentation
   if you plan to support earlier Python versions.

The slots array is usually used to define an extension module's “main”
module object (see `extension-modules` for details).
It can also be used to
`create extension modules dynamically`.

Unless specified otherwise, the same slot ID may not be repeated
in an array of slots.

### Metadata slots

**`Py_mod_name`**

   `Slot ID` for the name of the new module,
   as a NUL-terminated UTF8-encoded `const char *`.

   Note that modules are typically created using a
   `importlib.machinery.ModuleSpec`, and when they are, the
   name from the spec will be used instead of `Py_mod_name`.
   However, it is still recommended to include this slot for introspection
   and debugging purposes.

   New in version 3.15

      Use `PyModuleDef.m_name` instead to support previous versions.

**`Py_mod_doc`**

   `Slot ID` for the docstring of the new
   module, as a NUL-terminated UTF8-encoded `const char *`.

   Usually it is set to a variable created with `PyDoc_STRVAR`.

   New in version 3.15

      Use `PyModuleDef.m_doc` instead to support previous versions.

### Feature slots

**`Py_mod_abi`**

   `Slot ID` whose value points to
   a `PyABIInfo` structure describing the ABI that
   the extension is using.

   A suitable `PyABIInfo` variable can be defined using the
   `PyABIInfo_VAR` macro, as in:

```c
PyABIInfo_VAR(abi_info);

static PySlot mymodule_slots[] = {
   PySlot_DATA(Py_mod_abi, &abi_info),
   ...
};
```

   When creating a module, Python checks the value of this slot
   using `PyABIInfo_Check`.

   This slot is required, except for modules created from
   `PyModuleDef`.

   New in version 3.15

**`Py_mod_multiple_interpreters`**

   `Slot ID` whose value is one of:

   **`Py_MOD_MULTIPLE_INTERPRETERS_NOT_SUPPORTED`**

      The module does not support being imported in subinterpreters.

   **`Py_MOD_MULTIPLE_INTERPRETERS_SUPPORTED`**

      The module supports being imported in subinterpreters,
      but only when they share the main interpreter's GIL.
      (See `isolating-extensions-howto`.)

   **`Py_MOD_PER_INTERPRETER_GIL_SUPPORTED`**

      The module supports being imported in subinterpreters,
      even when they have their own GIL.
      (See `isolating-extensions-howto`.)

   This slot determines whether or not importing this module
   in a subinterpreter will fail.

   If `Py_mod_multiple_interpreters` is not specified, the import
   machinery defaults to `Py_MOD_MULTIPLE_INTERPRETERS_SUPPORTED`.

   For historical reasons, the values are declared as pointers (`void *`).
   When using `PySlot` arrays, use `PySlot_DATA` for
   `Py_mod_multiple_interpreters`:

```c
PySlot_DATA(Py_mod_multiple_interpreters,
            Py_MOD_PER_INTERPRETER_GIL_SUPPORTED)
```

   New in version 3.12

**`Py_mod_gil`**

   `Slot ID` whose value is one of:

   **`Py_MOD_GIL_USED`**

      The module depends on the presence of the global interpreter lock (GIL),
      and may access global state without synchronization.

   **`Py_MOD_GIL_NOT_USED`**

      The module is safe to run without an active GIL.

   This slot is ignored by Python builds not configured with
   this module will cause the GIL to be automatically enabled. See
   `whatsnew313-free-threaded-cpython` for more detail.

   If `Py_mod_gil` is not specified, the import machinery defaults to
   `Py_MOD_GIL_USED`.

   For historical reasons, the values are declared as pointers (`void *`).
   When using `PySlot` arrays, use `PySlot_DATA` for
   `Py_mod_gil`:

```c
PySlot_DATA(Py_mod_gil, Py_MOD_GIL_NOT_USED)
```

   New in version 3.13

### Creation and initialization slots

**`Py_mod_create`**

   `Slot ID` for a function that creates
   the module object itself.
   The function must have the signature:

   **`PyObject* create_module(PyObject *spec, PyModuleDef *def)`**

   The function will be called with:

   - *spec*: a `ModuleSpec`-like object, meaning that any attributes defined
     for `importlib.machinery.ModuleSpec` have matching semantics.
     However, any of the attributes may be missing.
   - *def*: `NULL`, or the module definition if the module is created from one.

   The function should return a new module object, or set an error
   and return `NULL`.

   This function should be kept minimal. In particular, it should not
   call arbitrary Python code, as trying to import the same module again may
   result in an infinite loop.

   If `Py_mod_create` is not specified, the import machinery will create
   a normal module object using `PyModule_New`. The name is taken from
   *spec*, not the definition, to allow extension modules to dynamically adjust
   to their place in the module hierarchy and be imported under different
   names through symlinks, all while sharing a single module definition.

   There is no requirement for the returned object to be an instance of
   `PyModule_Type`.
   However, some slots may only be used with
   `PyModule_Type` instances; in particular:

   - `Py_mod_exec`,
   - `module state slots` (`Py_mod_state_*`),
   - `Py_mod_token`.

   New in version 3.5

   Changed in version 3.15

      The *spec* argument may be a `ModuleSpec`-like object, rather than
      a true `importlib.machinery.ModuleSpec` instance.
      Note that previous versions of CPython did not enforce this.

      The *def* argument may now be `NULL`, since modules are not necessarily
      made from definitions.

**`Py_mod_exec`**

   `Slot ID` for a function that will
   `execute`, or initialize, the module.
   This function does the equivalent to executing the code of a Python module:
   typically, it adds classes and constants to the module.
   The signature of the function is:

   **`int exec_module(PyObject* module)`**

   See the `capi-module-support-functions` section for some useful
   functions to call.

   For backwards compatibility, the `PyModuleDef.m_slots` array may
   contain multiple `Py_mod_exec` slots; these are processed in the
   order they appear in the array.
   Elsewhere (that is, in arguments to `PyModule_FromSlotsAndSpec`
   and in return values of `PyModExport_{<name>}`), repeating the slot
   is not allowed.

   New in version 3.5

   Changed in version 3.15

      Repeated `Py_mod_exec` slots are disallowed, except in
      `PyModuleDef.m_slots`.

**`Py_mod_methods`**

   `Slot ID` for a table of module-level
   functions, as an array of `PyMethodDef` values suitable as the
   *functions* argument to `PyModule_AddFunctions`.

   Like other slot IDs, a slots array may only contain one
   `Py_mod_methods` entry.
   To add functions from multiple `PyMethodDef` arrays, call
   `PyModule_AddFunctions` in the `Py_mod_exec` function.

   The table must be statically allocated (or otherwise guaranteed to outlive
   the module object).

   New in version 3.15

      Use `PyModuleDef.m_methods` instead to support previous versions.

---
Source: Python documentation, https://docs.python.org/3/c-api/module.html. Licence: PSF License 2, examples 0BSD.
