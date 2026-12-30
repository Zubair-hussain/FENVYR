# Definition slots

To define `module objects` and
`classes` using the C API, you may use
an array of *slots* -- essentially, key-value pairs that describe features
of the object to create.
This decouples the data from the structures used at runtime, allowing CPython
-- and other Python C API implementations -- to update the structures without
breaking backwards compatibility.

This section documents slots in general.
For object-specific behavior and slot values, see documentation for functions
that apply slots:

- `PyType_FromSlots` for types;
- `PyModule_FromSlotsAndSpec` and `extension-export-hook`
  for modules.

When slots are passed to a function that applies them, the function will
not modify the slot array, nor any data it points to (recursively).
After the function is done, the caller is allowed to modify or deallocate
the array and any data it points to (recursively), except data
explicitly marked with `PySlot_STATIC`.

Except when documented otherwise, multiple slots with the same ID
(`PySlot.sl_id`) may not occur in a single slots array.

New in version 3.15

   Slot arrays generalize an earlier way of defining objects:
   using `PyType_Spec` with `PyType_Slot` for types, and
   `PyModuleDef` with `PyModuleDef_Slot` for modules.
   The earlier API is `soft deprecated`; there are no plans to remove it.

Entries of the slots array use the following structure:

**`PySlot`**

   An entry in a slots array. Defined as:

```c
typedef struct {
    uint16_t sl_id;
    uint16_t sl_flags;
    union {
        uint32_t sl_reserved;  // must be 0
    };
    union {
        void *sl_ptr;
        void (*sl_func)(void);
        Py_ssize_t sl_size;
        int64_t sl_int64;
        uint64_t sl_uint64;
    };
} PySlot;
```

   **`uint16_t sl_id`**

      A slot ID, chosen from:

      - `Py_slot_*` values documented in `pyslot-common-ids` below;
      - `Py_mod_*` values for modules, as documented in `c_module_slots`;
      - Values for types, as documented in `pyslot_type_slot_ids`.

      A `sl_id` of zero (`Py_slot_end`) marks the end of a
      slots array.

   **`void *sl_ptr`**

                 void (*sl_func)(void)
                 Py_ssize_t sl_size
                 int64_t sl_int64
                 uint64_t sl_uint64

      The data for the slot.
      These members are part of an anonymous union;
      the member to use depends on which data type is required by the slot ID:
      data pointer, function pointer, size, signed or unsigned
      integer, respectively.

      Except when documented otherwise for a specific slot ID, pointers
      (that is `sl_ptr` and `sl_func`) may not be NULL.

   **`uint16_t sl_flags`**

      Zero or more of the following flags, OR-ed together:

      **`PySlot_STATIC`**

         All data the slot points to is statically allocated and constant.
         Thus, the interpreter does not need to copy the information.

         This flag is implied for function pointers.

         The flag applies even to data the slot points to “indirectly”,
         except for slots nested via `Py_slot_subslots` which may
         have their own `PySlot_STATIC` flags.
         For example, if applied to a `Py_tp_members` slot that
         points to an array of `PyMemberDef` structures,
         then the entire array, as well as the name and doc strings
         in its elements, must be static and constant.

      **`PySlot_INTPTR`**

         The data is stored in `sl_ptr`; CPython will cast it to
         the appropriate type.

         This flag can simplify porting from the older `PyType_Slot`
         and `PyModuleDef_Slot` structures.

      **`PySlot_OPTIONAL`**

         If the slot ID is unknown, the interpreter should ignore the
         slot, rather than fail.

         For example, if Python 3.16 adds a new feature with a new slot ID,attr
         the corresponding slot may be marked `PySlot_OPTIONAL`
         so that Python 3.15 ignores it.

         Note that the "optionality" only applies to unknown slot IDs.
         This flag does not make Python skip invalid values of known slots.

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/c-api/slots.html. Licence: PSF License 2, examples 0BSD.
