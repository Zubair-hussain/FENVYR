# Frame objects: Internal frames

Unless using `523`, you will not need this.

**`_PyInterpreterFrame`**

   The interpreter's internal frame representation.

   New in version 3.11

**`PyObject* PyUnstable_InterpreterFrame_GetCode(struct _PyInterpreterFrame *frame);`**

    Return a `strong reference` to the code object for the frame.

   New in version 3.12

**`int PyUnstable_InterpreterFrame_GetLasti(struct _PyInterpreterFrame *frame);`**

   Return the byte offset into the last executed instruction.

   New in version 3.12

**`int PyUnstable_InterpreterFrame_GetLine(struct _PyInterpreterFrame *frame);`**

   Return the currently executing line number, or -1 if there is no line number.

   New in version 3.12

**`int PyUnstable_InterpreterFrame_GetLocal(struct _PyInterpreterFrame *frame, Py_ssize_t index, PyObject **result)`**

   Retrieve the local variable at *index*.
   To determine the index of a particular variable, use
   `PyUnstable_InterpreterFrame_GetCode` and
   `PyUnstable_Code_GetLocalPlusNames`.

   Cell and free variables are unboxed to their contents.  Free variables are
   resolved from the function closure, so this also works on a frame that has
   not started executing.

   * On success, store a new `strong reference` in *result* and return `1`.
   * If the slot is unset or hidden, store `NULL` in *result* and return `0`.
   * On error, raise an exception, store `NULL` in *result* and return `-1`.

   New in version 3.16

---
Source: Python documentation, https://docs.python.org/3/c-api/frame.html. Licence: PSF License 2, examples 0BSD.
