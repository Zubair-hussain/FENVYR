# Module Objects: Creating extension modules dynamically

The following functions may be used to create an extension module dynamically,
rather than from an extension's `export hook`.

**`PyObject *PyModule_FromSlotsAndSpec(const PySlot *slots, PyObject *spec)`**

   Create a new module object, given an array of `slots`
   and the `importlib.machinery.ModuleSpec` *spec*.

   The *slots* argument must point to an array of `PySlot`
   structures, terminated by an entry with slot ID of 0
   (typically written as `PySlot_END`).
   The array must include a `Py_mod_abi` entry.

   The *spec* argument may be any `ModuleSpec`-like object, as described
   in `Py_mod_create` documentation.
   Currently, the *spec* must have a `name` attribute.

   On success, return the new module.
   On error, return `NULL` with an exception set.

   Note that this does not process the module's execution slot
   (`Py_mod_exec`).
   Both `PyModule_FromSlotsAndSpec` and `PyModule_Exec`
   must be called to fully initialize a module.
   (See also `multi-phase-initialization`.)

   New in version 3.15

**`int PyModule_Exec(PyObject *module)`**

   Execute the `Py_mod_exec` slot(s) of *module*.

   On success, return 0.
   On error, return -1 with an exception set.

   For clarity: If *module* has no slots, for example if it uses
   `legacy single-phase initialization`,
   this function does nothing and returns 0.

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/c-api/module.html. Licence: PSF License 2, examples 0BSD.
