# Type Object Structures: Sequence Object Structures

**`PySequenceMethods`**

   This structure holds pointers to the functions which an object uses to
   implement the sequence protocol.

**`lenfunc PySequenceMethods.sq_length`**

   This function is used by `PySequence_Size` and
   `PyObject_Size`, and has the same signature.  It is also used for
   handling negative indices via the `PySequenceMethods.sq_item`
   and the `PySequenceMethods.sq_ass_item` slots.

**`binaryfunc PySequenceMethods.sq_concat`**

   This function is used by `PySequence_Concat` and has the same
   signature.  It is also used by the `+` operator, after trying the numeric
   addition via the `PyNumberMethods.nb_add` slot.

**`ssizeargfunc PySequenceMethods.sq_repeat`**

   This function is used by `PySequence_Repeat` and has the same
   signature.  It is also used by the `*` operator, after trying numeric
   multiplication via the `PyNumberMethods.nb_multiply` slot.

**`ssizeargfunc PySequenceMethods.sq_item`**

   This function is used by `PySequence_GetItem` and has the same
   signature.  It is also used by `PyObject_GetItem`, after trying
   the subscription via the `PyMappingMethods.mp_subscript` slot.
   This slot must be filled for the `PySequence_Check`
   function to return `1`, it can be `NULL` otherwise.

   Negative indexes are handled as follows: if the `PySequenceMethods.sq_length` slot is
   filled, it is called and the sequence length is used to compute a positive
   index which is passed to  `PySequenceMethods.sq_item`.  If `sq_length` is `NULL`,
   the index is passed as is to the function.

**`ssizeobjargproc PySequenceMethods.sq_ass_item`**

   This function is used by `PySequence_SetItem` and has the same
   signature.  It is also used by `PyObject_SetItem` and
   `PyObject_DelItem`, after trying the item assignment and deletion
   via the `PyMappingMethods.mp_ass_subscript` slot.
   This slot may be left to `NULL` if the object does not support
   item assignment and deletion.

**`objobjproc PySequenceMethods.sq_contains`**

   This function may be used by `PySequence_Contains` and has the same
   signature.  This slot may be left to `NULL`, in this case
   `PySequence_Contains` simply traverses the sequence until it
   finds a match.

**`binaryfunc PySequenceMethods.sq_inplace_concat`**

   This function is used by `PySequence_InPlaceConcat` and has the same
   signature.  It should modify its first operand, and return it.  This slot
   may be left to `NULL`, in this case `PySequence_InPlaceConcat`
   will fall back to `PySequence_Concat`.  It is also used by the
   augmented assignment `+=`, after trying numeric in-place addition
   via the `PyNumberMethods.nb_inplace_add` slot.

**`ssizeargfunc PySequenceMethods.sq_inplace_repeat`**

   This function is used by `PySequence_InPlaceRepeat` and has the same
   signature.  It should modify its first operand, and return it.  This slot
   may be left to `NULL`, in this case `PySequence_InPlaceRepeat`
   will fall back to `PySequence_Repeat`.  It is also used by the
   augmented assignment `*=`, after trying numeric in-place multiplication
   via the `PyNumberMethods.nb_inplace_multiply` slot.

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
