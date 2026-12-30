# Object Life Cycle: Life Events

The figure below illustrates the order of events that can occur throughout an
object's life.  An arrow from *A* to *B* indicates that event *B* can occur
after event *A* has occurred, with the arrow's label indicating the condition
that must be true for *B* to occur after *A*.

   :name: life-events-graph-description

   Explanation:

   * When a new object is constructed by calling its type:

     #. `PyTypeObject.tp_new` is called to create a new object.
     #. `PyTypeObject.tp_alloc` is directly called by
        `PyTypeObject.tp_new` to allocate the memory for the new
        object.
     #. `PyTypeObject.tp_init` initializes the newly created object.
        `tp_init` can be called again to re-initialize an object, if
        desired. The `tp_init` call can also be skipped entirely,
        for example by Python code calling `object.__new__`.

   * After `tp_init` completes, the object is ready to use.
   * Some time after the last reference to an object is removed:

     #. If an object is not marked as *finalized*, it might be finalized by
        marking it as *finalized* and calling its
        `PyTypeObject.tp_finalize` function.  Python does
        *not* finalize an object when the last reference to it is deleted; use
        `PyObject_CallFinalizerFromDealloc` to ensure that
        `PyTypeObject.tp_finalize` is always called.
     #. If the object is marked as finalized,
        `PyTypeObject.tp_clear` might be called by the garbage collector
        to clear references held by the object.  It is *not* called when the
        object's reference count reaches zero.
     #. `PyTypeObject.tp_dealloc` is called to destroy the object.
        To avoid code duplication, `PyTypeObject.tp_dealloc` typically
        calls into `PyTypeObject.tp_clear` to free up the object's
        references.
     #. When `PyTypeObject.tp_dealloc` finishes object destruction,
        it directly calls `PyTypeObject.tp_free` (usually set to
        `PyObject_Free` or `PyObject_GC_Del` automatically as
        appropriate for the type) to deallocate the memory.

   * The `PyTypeObject.tp_finalize` function is permitted to add a
     reference to the object if desired.  If it does, the object is
     *resurrected*, preventing its pending destruction.  (Only
     `tp_finalize` is allowed to resurrect an object;
     `PyTypeObject.tp_clear` and
     `PyTypeObject.tp_dealloc` cannot without calling into
     `tp_finalize`.)  Resurrecting an object may
     or may not cause the object's *finalized* mark to be removed.  Currently,
     Python does not remove the *finalized* mark from a resurrected object if
     it supports garbage collection (i.e., the `Py_TPFLAGS_HAVE_GC`
     flag is set) but does remove the mark if the object does not support
     garbage collection; either or both of these behaviors may change in the
     future.
   * `PyTypeObject.tp_dealloc` can optionally call
     `PyTypeObject.tp_finalize` via
     `PyObject_CallFinalizerFromDealloc` if it wishes to reuse that
     code to help with object destruction.  This is recommended because it
     guarantees that `tp_finalize` is always called before
     destruction.  See the `PyTypeObject.tp_dealloc` documentation
     for example code.
   * If the object is a member of a `cyclic isolate` and either
     `PyTypeObject.tp_clear` fails to break the reference cycle or
     the cyclic isolate is not detected (perhaps `gc.disable` was called,
     or the `Py_TPFLAGS_HAVE_GC` flag was erroneously omitted in one
     of the involved types), the objects remain indefinitely uncollectable
     (they "leak").  See `gc.garbage`.

   If the object is marked as supporting garbage collection (the
   `Py_TPFLAGS_HAVE_GC` flag is set in
   `PyTypeObject.tp_flags`), the following events are also possible:

   * The garbage collector occasionally calls
     `PyTypeObject.tp_traverse` to identify `cyclic isolates`.
   * When the garbage collector discovers a `cyclic isolate`, it
     finalizes one of the objects in the group by marking it as *finalized* and
     calling its `PyTypeObject.tp_finalize` function, if it has one.
     This repeats until the cyclic isolate doesn't exist or all of the objects
     have been finalized.
   * `PyTypeObject.tp_finalize` is permitted to resurrect the object
     by adding a reference from outside the `cyclic isolate`.  The new
     reference causes the group of objects to no longer form a cyclic isolate
     (the reference cycle may still exist, but if it does the objects are no
     longer isolated).
   * When the garbage collector discovers a `cyclic isolate` and all of
     the objects in the group have already been marked as *finalized*, the
     garbage collector clears one or more of the uncleared objects in the group
     (possibly concurrently) by calling each's
     `PyTypeObject.tp_clear` function.  This repeats as long as the
     cyclic isolate still exists and not all of the objects have been cleared.

---
Source: Python documentation, https://docs.python.org/3/c-api/lifecycle.html. Licence: PSF License 2, examples 0BSD.
