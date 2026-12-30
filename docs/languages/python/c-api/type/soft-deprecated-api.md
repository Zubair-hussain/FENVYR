# Type Objects: Soft-deprecated API

The following functions are `soft deprecated`.
They will continue to work, but new features will be added as slots for
`PyType_FromSlots`, not as arguments to new `PyType_From*` functions.

**`PyObject* PyType_FromMetaclass(PyTypeObject *metaclass, PyObject *module, PyType_Spec *spec, PyObject *bases)`**

   Create and return a `heap type` from the *spec*
   (see `Py_TPFLAGS_HEAPTYPE`).

   A non-`NULL` *metaclass* argument corresponds to the
   `Py_tp_metaclass` slot.

   A non-`NULL` *bases* argument corresponds to the `Py_tp_bases`
   slot, and takes precedence over `Py_tp_base` and
   `Py_tp_bases` slots.

   A non-`NULL` *module* argument corresponds to the
   `Py_tp_module` slot.

   This function calls `PyType_Ready` on the new type.

   Note that this function does *not* fully match the behavior of
   calling `type()` or using the `class` statement.
   See the note in `PyType_FromSlots` documentation for details.

   New in version 3.12

      Prefer `PyType_FromSlots` in new code.

**`PyObject* PyType_FromModuleAndSpec(PyObject *module, PyType_Spec *spec, PyObject *bases)`**

   Equivalent to `PyType_FromMetaclass(NULL, module, spec, bases)`.

   New in version 3.9

   Changed in version 3.10

      The function now accepts a single class as the *bases* argument and
      `NULL` as the `tp_doc` slot.

   Changed in version 3.12

      The function now finds and uses a metaclass corresponding to the provided
      base classes.  Previously, only `type` instances were returned.

      The `PyTypeObject.tp_new` of the metaclass is *ignored*.
      which may result in incomplete initialization.
      Creating classes whose metaclass overrides
      `PyTypeObject.tp_new` is deprecated.

   Changed in version 3.14

      Creating classes whose metaclass overrides
      `PyTypeObject.tp_new` is no longer allowed.

      Prefer `PyType_FromSlots` in new code.

**`PyObject* PyType_FromSpecWithBases(PyType_Spec *spec, PyObject *bases)`**

   Equivalent to `PyType_FromMetaclass(NULL, NULL, spec, bases)`.

   New in version 3.3

   Changed in version 3.12

      The function now finds and uses a metaclass corresponding to the provided
      base classes.  Previously, only `type` instances were returned.

      The `PyTypeObject.tp_new` of the metaclass is *ignored*.
      which may result in incomplete initialization.
      Creating classes whose metaclass overrides
      `PyTypeObject.tp_new` is deprecated.

   Changed in version 3.14

      Creating classes whose metaclass overrides
      `PyTypeObject.tp_new` is no longer allowed.

      Prefer `PyType_FromSlots` in new code.

**`PyObject* PyType_FromSpec(PyType_Spec *spec)`**

   Equivalent to `PyType_FromMetaclass(NULL, NULL, spec, NULL)`.

   Changed in version 3.12

      The function now finds and uses a metaclass corresponding to the
      base classes provided in *Py_tp_base[s]* slots.
      Previously, only `type` instances were returned.

      The `PyTypeObject.tp_new` of the metaclass is *ignored*.
      which may result in incomplete initialization.
      Creating classes whose metaclass overrides
      `PyTypeObject.tp_new` is deprecated.

   Changed in version 3.14

      Creating classes whose metaclass overrides
      `PyTypeObject.tp_new` is no longer allowed.

      Prefer `PyType_FromSlots` in new code.

**`PyType_Spec`**

   Structure defining a type's behavior, used for soft-deprecated functions
   like `PyType_FromMetaclass`.

   This structure contains several members that can instead be specified
   as `slots` for `PyType_FromSlots`,
   and an array of slot entries with a simpler structure.

   **`const char* name`**

      Corresponds to `Py_tp_name`.

   **`int basicsize`**

      If positive, corresponds to `Py_tp_basicsize`.

      If negative, corresponds to `Py_tp_extra_basicsize` set to
      the absolute value.

      Changed in version 3.12

         Previously, this field could not be negative.

   **`int itemsize`**

      Corresponds to `Py_tp_itemsize`.

   **`unsigned int flags`**

      Corresponds to `Py_tp_flags`.

   **`PyType_Slot *slots`**

      Array of `PyType_Slot` (not `PySlot`) structures.

      Terminated by the special slot value `{0, NULL}`.
      Each slot ID should be specified at most once.

      **`PyType_Slot`**

         Structure defining optional functionality of a type, used for
         soft-deprecated functions like `PyType_FromMetaclass`.

         Note that a `PyType_Slot` array may be included in a
         `PySlot` array using `Py_tp_slots`,
         and vice versa using `Py_slot_subslots`.

         Each `PyType_Slot` structure `tpslot` is interpreted
         as the following `PySlot` structure:

```python
(PySlot){
   .sl_id=tpslot.slot,
   .sl_flags=PySlot_INTPTR | sub_static,
   .sl_ptr=tpslot.pfunc
}
```

         where `sub_static` is `PySlot_STATIC` if the slot requires
         the flag (such as for `Py_tp_methods`), or if this flag
         is present on the "parent" `Py_tp_slots` slot (if any).

         **`int slot`**

            Corresponds to `PySlot.sl_id`.

         **`void *pfunc`**

            Corresponds to `PySlot.sl_ptr`.

---
Source: Python documentation, https://docs.python.org/3/c-api/type.html. Licence: PSF License 2, examples 0BSD.
