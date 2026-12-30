# Type Object Structures: PyVarObject Slots

`PyVarObject.ob_size`

   For `statically allocated type objects`, this should be
   initialized to zero. For `dynamically allocated type objects`, this field has a special internal meaning.

   This field should be accessed using the `Py_SIZE()` macro.

   **Inheritance:**

   This field is not inherited by subtypes.

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
