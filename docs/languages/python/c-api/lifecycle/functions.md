# Object Life Cycle: Functions

To allocate and free memory, see `allocating-objects`.

**`void PyObject_CallFinalizer(PyObject *op)`**

   Finalizes the object as described in `PyTypeObject.tp_finalize`.
   Call this function (or `PyObject_CallFinalizerFromDealloc`) instead
   of calling `PyTypeObject.tp_finalize` directly because this
   function may deduplicate multiple calls to `tp_finalize`.
   Currently, calls are only deduplicated if the type supports garbage
   collection (i.e., the `Py_TPFLAGS_HAVE_GC` flag is set); this may
   change in the future.

   New in version 3.4

**`int PyObject_CallFinalizerFromDealloc(PyObject *op)`**

   Same as `PyObject_CallFinalizer` but meant to be called at the
   beginning of the object's destructor (`PyTypeObject.tp_dealloc`).
   There must not be any references to the object.  If the object's finalizer
   resurrects the object, this function returns -1; no further destruction
   should happen.  Otherwise, this function returns 0 and destruction can
   continue normally.

   New in version 3.4

   **See also:**

      `PyTypeObject.tp_dealloc` for example code.

---
Source: Python documentation, https://docs.python.org/3/c-api/lifecycle.html. Licence: PSF License 2, examples 0BSD.
