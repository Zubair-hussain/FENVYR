# Definition slots: Common slot IDs

The following slot IDs may be used in both type and module definitions.

**`Py_slot_end`**

   Marks the end of a slots array.
   Defined as zero.

   New in version 3.15

**`Py_slot_subslots`**

   Nested slots array.

   The value (`PySlot.sl_ptr`) should point to an array of
   `PySlot` structures.
   The slots in the array (up to but not including the zero-ID
   terminator) will be treated as if they were inserted if the current
   slot array, at the point `Py_slot_subslots` appears.

   Slot nesting depth is limited to 5 levels.
   This restriction may be lifted in the future.

   New in version 3.15

**`Py_slot_invalid`**

   Reserved; will always be treated as an unknown slot ID.
   Defined as `UINT16_MAX` (`0xFFFF`).

   When used with the `PySlot_OPTIONAL` flag, defines a slot with
   no effect.
   Without the flag, processing a slot with this ID will fail.

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/c-api/slots.html. Licence: PSF License 2, examples 0BSD.
