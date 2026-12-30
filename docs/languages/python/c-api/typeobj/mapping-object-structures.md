# Type Object Structures: Mapping Object Structures

**`PyMappingMethods`**

   This structure holds pointers to the functions which an object uses to
   implement the mapping protocol.  It has three members:

**`lenfunc PyMappingMethods.mp_length`**

   This function is used by `PyMapping_Size` and
   `PyObject_Size`, and has the same signature.  This slot may be set to
   `NULL` if the object has no defined length.

**`binaryfunc PyMappingMethods.mp_subscript`**

   This function is used by `PyObject_GetItem` and
   `PySequence_GetSlice`, and has the same signature as
   `PyObject_GetItem`.  This slot must be filled for the
   `PyMapping_Check` function to return `1`, it can be `NULL`
   otherwise.

**`objobjargproc PyMappingMethods.mp_ass_subscript`**

   This function is used by `PyObject_SetItem`,
   `PyObject_DelItem`, `PySequence_SetSlice` and
   `PySequence_DelSlice`.  It has the same signature as
   `PyObject_SetItem`, but *v* can also be set to `NULL` to delete
   an item.  If this slot is `NULL`, the object does not support item
   assignment and deletion.

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
