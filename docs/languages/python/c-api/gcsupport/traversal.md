# Supporting Cyclic Garbage Collection: Traversal

The `PyTypeObject.tp_traverse` handler must have the following type:

**`int (*traverseproc)(PyObject *self, visitproc visit, void *arg)`**

   Traversal function for a garbage-collected object, used by the garbage
   collector to detect reference cycles.
   Implementations must call the
   *visit* function for each object directly contained by *self*, with the
   parameters to *visit* being the contained object and the *arg* value passed
   to the handler.  The *visit* function must not be called with a `NULL`
   object argument.  If *visit* returns a non-zero value, that value should be
   returned immediately.
   Otherwise, return zero.

   The garbage collector can call `PyTypeObject.tp_traverse` more
   than once for the same object during a collection.  If the object's
   references do not change, each traversal must visit the same references.
   In particular, do not skip a reference because a lock is busy.
   If one traversal visits a reference and a later traversal skips it, the
   collector can clear an object that is still reachable.

   A typical `tp_traverse` function calls the `Py_VISIT`
   convenience macro on each of the instance's members that are Python
   objects that the instance owns.
   For example, this is a (slightly outdated) traversal function for
   the `threading.local` class:

```python
static int
local_traverse(PyObject *op, visitproc visit, void *arg)
{
    localobject *self = (localobject *) op;
    Py_VISIT(Py_TYPE(self));
    Py_VISIT(self->args);
    Py_VISIT(self->kw);
    Py_VISIT(self->dict);
    return 0;
}
```

   **Note:**
      `Py_VISIT` requires the *visit* and *arg* parameters to
      `local_traverse` to have these specific names; don't name them just
      anything.

   Instances of `heap-allocated types` hold a reference to
   their type. Their traversal function must therefore visit the type:

```python
Py_VISIT(Py_TYPE(self));
```

   Alternately, the type may delegate this responsibility by
   calling `tp_traverse` of a heap-allocated superclass (or another
   heap-allocated type, if applicable).
   If they do not, the type object may not be garbage-collected.

   If the `Py_TPFLAGS_MANAGED_DICT` bit is set in the
   `PyTypeObject.tp_flags` field, the traverse function must call
   `PyObject_VisitManagedDict` like this:

```python
int err = PyObject_VisitManagedDict((PyObject*)self, visit, arg);
if (err) {
    return err;
}
```

   Only the members that the instance *owns* (by having
   `strong references` to them) must be
   visited. For instance, if an object supports weak references via the
   `PyTypeObject.tp_weaklist` slot, the pointer supporting
   the linked list (what *tp_weaklist* points to) must **not** be
   visited as the instance does not directly own the weak references to itself.

   The traversal function has a limitation:

   **Warning:**

      The traversal function must not have any side effects.  Implementations
      may not modify the reference counts of any Python objects nor create or
      destroy any Python objects, directly or indirectly.

   This means that *most* Python C API functions may not be used, since
   they can raise a new exception, return a new reference to a result object,
   have internal logic that uses side effects.
   Also, unless documented otherwise, functions that happen to not have side
   effects may start having them in future versions, without warning.

   For a list of safe functions, see a
   `separate section` below.

   **Note:**

      The `Py_VISIT` call may be skipped for those members that provably
      cannot participate in reference cycles.
      In the `local_traverse` example above, there is also a `self->key`
      member, but it can only be `NULL` or a Python string and therefore
      cannot be part of a reference cycle.

      On the other hand, even if you know a member can never be part of a cycle,
      as a debugging aid you may want to visit it anyway just so the `gc`
      module's `gc.get_referents` function will include it.

   **Note:**

      The `PyTypeObject.tp_traverse` function can be called from any
      thread.

      **CPython detail:**

         Garbage collection is a "stop-the-world" operation:
         even in `free threading` builds, only one thread state is
         `attached` when `tp_traverse`
         handlers run.

   Changed in version 3.9

      Heap-allocated types are expected to visit `Py_TYPE(self)` in
      `tp_traverse`.  In earlier versions of Python, due to
      [bug 40217](https://bugs.python.org/issue40217), doing this
      may lead to crashes in subclasses.

To simplify writing `PyTypeObject.tp_traverse` handlers,
a `Py_VISIT` macro is provided.
In order to use this macro, the `PyTypeObject.tp_traverse`
implementation must name its arguments exactly *visit* and *arg*:

**`Py_VISIT(o)`**

   If the `PyObject *` *o* is not `NULL`, call the *visit*
   callback, with arguments *o* and *arg*.
   If *visit* returns a non-zero value, then return it.

   This corresponds roughly to:

```python
#define Py_VISIT(o)                             \
   if (o) {                                    \
      int visit_result = visit(o, arg);         \
      if (visit_result != 0) {                  \
         return visit_result;                   \
      }                                         \
   }
```

### Traversal-safe functions

The following functions and macros are safe to use in a
`PyTypeObject.tp_traverse` handler:

* the *visit* function passed to `tp_traverse`
* `Py_VISIT`
* `Py_SIZE`
* `Py_TYPE`: if called from a `tp_traverse` handler,
  `Py_TYPE`'s result will be valid for the duration of the handler call
* `PyObject_VisitManagedDict`
* `PyObject_TypeCheck`, `PyType_IsSubtype`,
  `PyType_HasFeature`
* `Py{<type>}_Check` and `Py{<type>}_CheckExact` -- for example,
  `PyTuple_Check`
* `duringgc-functions`

### "DuringGC" functions

The following functions should *only* be used in a
`PyTypeObject.tp_traverse` handler; calling them in other
contexts may have unintended consequences.

These functions act like their counterparts without the `_DuringGC` suffix,
but they are guaranteed to not have side effects, they do not set an exception
on failure, and they return/set `borrowed references`
as detailed in the individual documentation.

Note that these functions may fail (return `NULL` or `-1`),
but as they do not set an exception, no error information is available.
In some cases, failure is not distinguishable from a successful `NULL` result.

**`void *PyObject_GetTypeData_DuringGC(PyObject *o, PyTypeObject *cls)`**

                void *PyObject_GetItemData_DuringGC(PyObject *o)
                void *PyType_GetModuleState_DuringGC(PyTypeObject *type)
                void *PyModule_GetState_DuringGC(PyObject *module)
                int PyModule_GetToken_DuringGC(PyObject *module, void** result)

   See `duringgc-functions` for common information.

   New in version 3.15

   **See also:**

      `PyObject_GetTypeData`,
      `PyObject_GetItemData`,
      `PyType_GetModuleState`,
      `PyModule_GetState`,
      `PyModule_GetToken`,
      `PyType_GetBaseByToken`

**`int PyType_GetBaseByToken_DuringGC(PyTypeObject *type, void *tp_token, PyTypeObject **result)`**

   See `duringgc-functions` for common information.

   Sets *\*result* to a `borrowed reference` rather than a strong one.
   The reference is valid for the duration
   of the `tp_traverse` handler call.

   New in version 3.15

   **See also:** `PyType_GetBaseByToken`

**`PyObject* PyType_GetModule_DuringGC(PyTypeObject *type)`**

                PyObject* PyType_GetModuleByToken_DuringGC(PyTypeObject *type, const void *mod_token)

   See `duringgc-functions` for common information.

   These functions return a `borrowed reference`, which is
   valid for the duration of the `tp_traverse` handler call.

   New in version 3.15

   **See also:**

      `PyType_GetModule`,
      `PyType_GetModuleByToken`

---
Source: Python documentation, https://docs.python.org/3/c-api/gcsupport.html. Licence: PSF License 2, examples 0BSD.
