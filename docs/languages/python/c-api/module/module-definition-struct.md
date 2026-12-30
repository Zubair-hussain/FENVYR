# Module Objects: Module definition struct

Traditionally, extension modules were defined using a *module definition*
as the “description" of how a module should be created.
Rather than using an array of `slots` directly,
the definition has dedicated members for most common functionality,
and allows additional slots as an extension mechanism.

This way of defining modules is still available and there are no plans to
remove it.

**`PyModuleDef`**

   The module definition struct, which holds information needed to create
   a module object.

   This structure must be statically allocated (or be otherwise guaranteed
   to be valid while any modules created from it exist).
   Usually, there is only one variable of this type for each extension module
   defined this way.

   The struct, including all members, is part of the
   `Stable ABI` for non-free-threaded builds (`abi3`).
   In the Stable ABI for free-threaded builds (`abi3t`),
   this struct is opaque, and unusable in practice; see `pymoduledef_slot`
   for a replacement.

   **`PyModuleDef_Base m_base`**

      Always initialize this member to `PyModuleDef_HEAD_INIT`:

      **`PyModuleDef_Base`**

         The type of `PyModuleDef.m_base`.

         The struct is part of the `Stable ABI` for
         non-free-threaded builds (`abi3`).
         In the Stable ABI for Free-Threaded Builds
         (`abi3t`), this struct is opaque, and unusable in practice.

      **`PyModuleDef_HEAD_INIT`**

         The required initial value for `PyModuleDef.m_base`.

   **`const char *m_name`**

      Corresponds to the `Py_mod_name` slot.

   **`const char *m_doc`**

      These members correspond to the `Py_mod_doc` slot.
      Setting this to NULL is equivalent to omitting the slot.

   **`Py_ssize_t m_size`**

      Corresponds to the `Py_mod_state_size` slot.
      Setting this to zero is equivalent to omitting the slot.

      When using `legacy single-phase initialization`
      or when creating modules dynamically using `PyModule_Create`
      or `PyModule_Create2`, `m_size` may be set to -1.
      This indicates that the module does not support sub-interpreters,
      because it has global state.

   **`PyMethodDef *m_methods`**

      Corresponds to the `Py_mod_methods` slot.
      Setting this to NULL is equivalent to omitting the slot.

   **`PyModuleDef_Slot* m_slots`**

      An array of additional slots, terminated by a `{0, NULL}` entry.
      Note that the entries use the older `PyModuleDef_Slot` structure,
      rather than `PySlot`.

      If the array contains slots corresponding to `PyModuleDef`
      members, the values must match.
      For example, if you use `Py_mod_name` in `m_slots`,
      `PyModuleDef.m_name` must be set to the same pointer
      (not just an equal string).

      Changed in version 3.5

         Prior to version 3.5, this member was always set to `NULL`,
         and was defined as:

           **`inquiry m_reload`**

      **`PyModuleDef_Slot`**

         Older structure defining additional slots of a module.

         Note that a `PyModuleDef_Slot` array may be included in a
         `PySlot` array using `Py_mod_slots`,
         and vice versa using `Py_slot_subslots`.

         Each `PyModuleDef_Slot` structure `modslot` is interpreted
         as the following `PySlot` structure:

```python
(PySlot){
   .sl_id=modslot.slot,
   .sl_flags=PySlot_INTPTR | sub_static,
   .sl_ptr=modslot.value
}
```

         where `sub_static` is `PySlot_STATIC` if the slot requires
         the flag (such as for `Py_mod_methods`), or if this flag
         is present on the "parent" `Py_mod_slots` slot (if any).

         **`int slot`**

            Corresponds to `PySlot.sl_id`.

         **`void* value`**

            Corresponds to `PySlot.sl_ptr`.

         New in version 3.5

   **`traverseproc m_traverse`**

                 inquiry m_clear
                 freefunc m_free

      These members correspond to the `Py_mod_state_traverse`,
      `Py_mod_state_clear`, and `Py_mod_state_free` slots,
      respectively.

      Setting these members to NULL is equivalent to omitting the
      corresponding slots.

      Changed in version 3.9

         `m_traverse`, `m_clear` and `m_free`
         functions are no longer called before the module state is allocated.

**`PyTypeObject PyModuleDef_Type`**

   The type of `PyModuleDef` objects.

**`Py_mod_slots`**

   `Slot ID` that works like
   `Py_slot_subslots`, except it specifies an array of
   `PyModuleDef_Slot` structures.

   New in version 3.15

The following API can be used to create modules from a `PyModuleDef`
struct:

**`PyObject* PyModule_Create(PyModuleDef *def)`**

   Create a new module object, given the definition in *def*.
   This is a macro that calls `PyModule_Create2` with
   *module_api_version* set to `PYTHON_API_VERSION`, or
   to `PYTHON_ABI_VERSION` if using the
   `limited API`.

**`PyObject* PyModule_Create2(PyModuleDef *def, int module_api_version)`**

   Create a new module object, given the definition in *def*, assuming the
   API version *module_api_version*.  If that version does not match the version
   of the running interpreter, a `RuntimeWarning` is emitted.

   Return `NULL` with an exception set on error.

   This function does not support slots.
   The `PyModuleDef.m_slots` member of *def* must be `NULL`.

   **Note:**

      Most uses of this function should be using `PyModule_Create`
      instead; only use this if you are sure you need it.

**`PyObject * PyModule_FromDefAndSpec(PyModuleDef *def, PyObject *spec)`**

   This macro calls `PyModule_FromDefAndSpec2` with
   *module_api_version* set to `PYTHON_API_VERSION`, or
   to `PYTHON_ABI_VERSION` if using the
   `limited API`.

   New in version 3.5

      Prefer `PyModule_FromSlotsAndSpec` in new code.

**`PyObject * PyModule_FromDefAndSpec2(PyModuleDef *def, PyObject *spec, int module_api_version)`**

   Create a new module object, given the definition in *def* and the
   ModuleSpec *spec*, assuming the API version *module_api_version*.
   If that version does not match the version of the running interpreter,
   a `RuntimeWarning` is emitted.

   Return `NULL` with an exception set on error.

   Note that this does not process execution slots (`Py_mod_exec`).
   Both `PyModule_FromDefAndSpec` and `PyModule_ExecDef` must be called
   to fully initialize a module.

   **Note:**

      Most uses of this function should be using `PyModule_FromDefAndSpec`
      instead; only use this if you are sure you need it.

   New in version 3.5

      Prefer `PyModule_FromSlotsAndSpec` in new code.

**`int PyModule_ExecDef(PyObject *module, PyModuleDef *def)`**

   Process any execution slots (`Py_mod_exec`) given in *def*.

   New in version 3.5

      To run a module's own execution slots, prefer `PyModule_Exec`,
      which works on modules that were not created from a
      `PyModuleDef` structure.

**`PYTHON_API_VERSION`**

             PYTHON_API_STRING

   The C API version, as an integer (`1013`) and string (`"1013"`), respectively.
   Defined for backwards compatibility.

   Currently, this constant is not updated in new Python versions, and is not
   useful for versioning. This may change in the future.

**`PYTHON_ABI_VERSION`**

             PYTHON_ABI_STRING

   Defined as `3` and `"3"`, respectively, for backwards compatibility.

   Currently, this constant is not updated in new Python versions, and is not
   useful for versioning. This may change in the future.

---
Source: Python documentation, https://docs.python.org/3/c-api/module.html. Licence: PSF License 2, examples 0BSD.
