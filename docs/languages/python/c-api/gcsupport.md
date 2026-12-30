# Supporting Cyclic Garbage Collection

Python's support for detecting and collecting garbage which involves circular
references requires support from object types which are "containers" for other
objects which may also be containers.  Types which do not store references to
other objects, or which only store references to atomic types (such as numbers
or strings), do not need to provide any explicit support for garbage
collection.

To create a container type, the `PyTypeObject.tp_flags` field of the type object must
include the `Py_TPFLAGS_HAVE_GC` and provide an implementation of the
`PyTypeObject.tp_traverse` handler.  If instances of the type are mutable, a
`PyTypeObject.tp_clear` implementation must also be provided.

`Py_TPFLAGS_HAVE_GC`
   Objects with a type with this flag set must conform with the rules
   documented here.  For convenience these objects will be referred to as
   container objects.

Constructors for container types must conform to two rules:

#. The memory for the object must be allocated using `PyObject_GC_New`
   or `PyObject_GC_NewVar`.

#. Once all the fields which may contain references to other containers are
   initialized, it must call `PyObject_GC_Track`.

Similarly, the deallocator for the object must conform to a similar pair of
rules:

#. Before fields which refer to other containers are invalidated,
   `PyObject_GC_UnTrack` must be called.

#. The object's memory must be deallocated using `PyObject_GC_Del`.

   **Warning:**
      If a type adds the Py_TPFLAGS_HAVE_GC, then it *must* implement at least
      a `PyTypeObject.tp_traverse` handler or explicitly use one
      from a base class.

      When calling `PyType_Ready` or some of the APIs that indirectly
      call it like `PyType_FromSpecWithBases` or
      `PyType_FromSpec` the interpreter will automatically populate the
      `PyTypeObject.tp_flags`, `PyTypeObject.tp_traverse`
      and `PyTypeObject.tp_clear` fields if the type inherits from a
      class that implements the garbage collector protocol and the child class
      does *not* include the `Py_TPFLAGS_HAVE_GC` flag.

**`PyObject_GC_New(TYPE, typeobj)`**

   Analogous to `PyObject_New` but for container objects with the
   `Py_TPFLAGS_HAVE_GC` flag set.

   Do not call this directly to allocate memory for an object; call the type's
   `PyTypeObject.tp_alloc` slot instead.

   When populating a type's `PyTypeObject.tp_alloc` slot,
   `PyType_GenericAlloc` is preferred over a custom function that
   simply calls this macro.

   Memory allocated by this macro must be freed with
   `PyObject_GC_Del` (usually called via the object's
   `PyTypeObject.tp_free` slot).

   **See also:**

      * `PyObject_GC_Del`
      * `PyObject_New`
      * `PyType_GenericAlloc`
      * `PyTypeObject.tp_alloc`

**`PyObject_GC_NewVar(TYPE, typeobj, size)`**

   Analogous to `PyObject_NewVar` but for container objects with the
   `Py_TPFLAGS_HAVE_GC` flag set.

   Do not call this directly to allocate memory for an object; call the type's
   `PyTypeObject.tp_alloc` slot instead.

   When populating a type's `PyTypeObject.tp_alloc` slot,
   `PyType_GenericAlloc` is preferred over a custom function that
   simply calls this macro.

   Memory allocated by this macro must be freed with
   `PyObject_GC_Del` (usually called via the object's
   `PyTypeObject.tp_free` slot).

   **See also:**

      * `PyObject_GC_Del`
      * `PyObject_NewVar`
      * `PyType_GenericAlloc`
      * `PyTypeObject.tp_alloc`

**`PyObject* PyUnstable_Object_GC_NewWithExtraData(PyTypeObject *type, size_t extra_size)`**

   Analogous to `PyObject_GC_New` but allocates *extra_size*
   bytes at the end of the object (at offset
   `PyTypeObject.tp_basicsize`).
   The allocated memory is initialized to zeros,
   except for the `Python object header`.

   The extra data will be deallocated with the object, but otherwise it is
   not managed by Python.

   Memory allocated by this function must be freed with
   `PyObject_GC_Del` (usually called via the object's
   `PyTypeObject.tp_free` slot).

   **Warning:**
      The function is marked as unstable because the final mechanism
      for reserving extra data after an instance is not yet decided.
      For allocating a variable number of fields, prefer using
      `PyVarObject` and `PyTypeObject.tp_itemsize`
      instead.

   New in version 3.12

**`PyObject_GC_Resize(TYPE, op, newsize)`**

   Resize an object allocated by `PyObject_GC_NewVar`.
   Returns the resized object of type `TYPE*` (refers to any C type)
   or `NULL` on failure.

   *op* must be of type `PyVarObject *`
   and must not be tracked by the collector yet.
   *newsize* must be of type `Py_ssize_t`.

**`void PyObject_GC_Track(PyObject *op)`**

   Adds the object *op* to the set of container objects tracked by the
   collector.  The collector can run at unexpected times so objects must be
   valid while being tracked.  This should be called once all the fields
   followed by the `PyTypeObject.tp_traverse` handler become valid, usually near the
   end of the constructor.

**`int PyObject_IS_GC(PyObject *obj)`**

   Returns non-zero if the object implements the garbage collector protocol,
   otherwise returns 0.

   The object cannot be tracked by the garbage collector if this function returns 0.

**`int PyObject_GC_IsTracked(PyObject *op)`**

   Returns 1 if the object type of *op* implements the GC protocol and *op* is being
   currently tracked by the garbage collector and 0 otherwise.

   This is analogous to the Python function `gc.is_tracked`.

   New in version 3.9

**`int PyObject_GC_IsFinalized(PyObject *op)`**

   Returns 1 if the object type of *op* implements the GC protocol and *op* has been
   already finalized by the garbage collector and 0 otherwise.

   This is analogous to the Python function `gc.is_finalized`.

   New in version 3.9

**`void PyObject_GC_Del(void *op)`**

   Releases memory allocated to an object using `PyObject_GC_New` or
   `PyObject_GC_NewVar`.

   Do not call this directly to free an object's memory; call the type's
   `PyTypeObject.tp_free` slot instead.

   Do not use this for memory allocated by `PyObject_New`,
   `PyObject_NewVar`, or related allocation functions; use
   `PyObject_Free` instead.

   **See also:**

      * `PyObject_Free` is the non-GC equivalent of this function.
      * `PyObject_GC_New`
      * `PyObject_GC_NewVar`
      * `PyType_GenericAlloc`
      * `PyTypeObject.tp_free`

**`void PyObject_GC_UnTrack(void *op)`**

   Remove the object *op* from the set of container objects tracked by the
   collector.  Note that `PyObject_GC_Track` can be called again on
   this object to add it back to the set of tracked objects.  The deallocator
   (`PyTypeObject.tp_dealloc` handler) should call this for the object before any of
   the fields used by the `PyTypeObject.tp_traverse` handler become invalid.

Changed in version 3.8

   The `_PyObject_GC_TRACK` and `_PyObject_GC_UNTRACK` macros
   have been removed from the public C API.

The `PyTypeObject.tp_traverse` handler accepts a function parameter of this type:

**`int (*visitproc)(PyObject *object, void *arg)`**

   Type of the visitor function passed to the `PyTypeObject.tp_traverse` handler.
   The function should be called with an object to traverse as *object* and
   the third parameter to the `PyTypeObject.tp_traverse` handler as *arg*.  The
   Python core uses several visitor functions to implement cyclic garbage
   detection; it's not expected that users will need to write their own
   visitor functions.

The `PyTypeObject.tp_clear` handler must be of the `inquiry` type, or `NULL`
if the object is immutable.

**`int (*inquiry)(PyObject *self)`**

   Drop references that may have created reference cycles.  Immutable objects
   do not have to define this method since they can never directly create
   reference cycles.  Note that the object must still be valid after calling
   this method (don't just call `Py_DECREF` on a reference).  The
   collector will call this method if it detects that this object is involved
   in a reference cycle.

---
Source: Python documentation, https://docs.python.org/3/c-api/gcsupport.html. Licence: PSF License 2, examples 0BSD.
