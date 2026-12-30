# Type Object Structures: Slot Type typedefs

**`PyObject *(*allocfunc)(PyTypeObject *cls, Py_ssize_t nitems)`**

   The purpose of this function is to separate memory allocation from memory
   initialization.  It should return a pointer to a block of memory of adequate
   length for the instance, suitably aligned, and initialized to zeros, but with
   `PyObject.ob_refcnt` set to `1` and `PyObject.ob_type` set to the type argument.  If
   the type's `PyTypeObject.tp_itemsize` is non-zero, the object's `PyVarObject.ob_size` field
   should be initialized to *nitems* and the length of the allocated memory block
   should be `tp_basicsize + nitems*tp_itemsize`, rounded up to a multiple of
   `sizeof(void*)`; otherwise, *nitems* is not used and the length of the block
   should be `PyTypeObject.tp_basicsize`.

   This function should not do any other instance initialization, not even to
   allocate additional memory; that should be done by `PyTypeObject.tp_new`.

**`void (*destructor)(PyObject *)`**

**`void (*freefunc)(void *)`**

   See `PyTypeObject.tp_free`.

**`PyObject *(*newfunc)(PyTypeObject *, PyObject *, PyObject *)`**

   See `PyTypeObject.tp_new`.

**`int (*initproc)(PyObject *, PyObject *, PyObject *)`**

   See `PyTypeObject.tp_init`.

**`PyObject *(*reprfunc)(PyObject *)`**

   See `PyTypeObject.tp_repr`.

**`PyObject *(*getattrfunc)(PyObject *self, char *attr)`**

   Return the value of the named attribute for the object.

**`int (*setattrfunc)(PyObject *self, char *attr, PyObject *value)`**

   Set the value of the named attribute for the object.
   The value argument is set to `NULL` to delete the attribute.

**`PyObject *(*getattrofunc)(PyObject *self, PyObject *attr)`**

   Return the value of the named attribute for the object.

   See `PyTypeObject.tp_getattro`.

**`int (*setattrofunc)(PyObject *self, PyObject *attr, PyObject *value)`**

   Set the value of the named attribute for the object.
   The value argument is set to `NULL` to delete the attribute.

   See `PyTypeObject.tp_setattro`.

**`PyObject *(*descrgetfunc)(PyObject *, PyObject *, PyObject *)`**

   See `PyTypeObject.tp_descr_get`.

**`int (*descrsetfunc)(PyObject *, PyObject *, PyObject *)`**

   See `PyTypeObject.tp_descr_set`.

**`Py_hash_t (*hashfunc)(PyObject *)`**

   See `PyTypeObject.tp_hash`.

**`PyObject *(*richcmpfunc)(PyObject *, PyObject *, int)`**

   See `PyTypeObject.tp_richcompare`.

**`PyObject *(*getiterfunc)(PyObject *)`**

   See `PyTypeObject.tp_iter`.

**`PyObject *(*iternextfunc)(PyObject *)`**

   See `PyTypeObject.tp_iternext`.

**`Py_ssize_t (*lenfunc)(PyObject *)`**

**`int (*getbufferproc)(PyObject *, Py_buffer *, int)`**

**`void (*releasebufferproc)(PyObject *, Py_buffer *)`**

**`PyObject *(*unaryfunc)(PyObject *)`**

**`PyObject *(*binaryfunc)(PyObject *, PyObject *)`**

**`PySendResult (*sendfunc)(PyObject *, PyObject *, PyObject **)`**

   See `PyAsyncMethods.am_send`.

**`PyObject *(*ternaryfunc)(PyObject *, PyObject *, PyObject *)`**

**`PyObject *(*ssizeargfunc)(PyObject *, Py_ssize_t)`**

**`int (*ssizeobjargproc)(PyObject *, Py_ssize_t, PyObject *)`**

**`int (*objobjproc)(PyObject *, PyObject *)`**

**`int (*objobjargproc)(PyObject *, PyObject *, PyObject *)`**

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
