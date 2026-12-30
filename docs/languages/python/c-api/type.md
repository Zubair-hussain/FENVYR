# Type Objects

**`PyTypeObject`**

   The C structure of the objects used to describe built-in types.

**`PyTypeObject PyType_Type`**

   This is the type object for type objects; it is the same object as
   `type` in the Python layer.

**`int PyType_Check(PyObject *o)`**

   Return non-zero if the object *o* is a type object, including instances of
   types derived from the standard type object.  Return 0 in all other cases.
   This function always succeeds.

**`int PyType_CheckExact(PyObject *o)`**

   Return non-zero if the object *o* is a type object, but not a subtype of
   the standard type object.  Return 0 in all other cases.  This function
   always succeeds.

**`unsigned int PyType_ClearCache()`**

   Clear the internal lookup cache. Return the current version tag.

   Changed in version 3.16
      This function is now a no-op as the type cache is now implemented
      per-type. It still returns the current version tag.

**`unsigned long PyType_GetFlags(PyTypeObject* type)`**

   Return the `PyTypeObject.tp_flags` member of *type*. This function is primarily
   meant for use with `Py_LIMITED_API`; the individual flag bits are
   guaranteed to be stable across Python releases, but access to
   `PyTypeObject.tp_flags` itself is not part of the `limited API`.

   New in version 3.2

   Changed in version 3.4
      The return type is now `unsigned long` rather than `long`.

**`PyObject* PyType_GetDict(PyTypeObject* type)`**

   Return the type object's internal namespace, which is otherwise only
   exposed via a read-only proxy (`cls.__dict__`).
   This is a
   replacement for accessing `PyTypeObject.tp_dict` directly.
   The returned dictionary must be treated as read-only.

   This function is meant for specific embedding and language-binding cases,
   where direct access to the dict is necessary and indirect access
   (e.g. via the proxy or `PyObject_GetAttr`) isn't adequate.

   Extension modules should continue to use `tp_dict`,
   directly or indirectly, when setting up their own types.

   New in version 3.12

**`void PyType_Modified(PyTypeObject *type)`**

   Invalidate the internal lookup cache for the type and all of its
   subtypes.  This function must be called after any manual
   modification of the attributes or base classes of the type.

**`int PyType_AddWatcher(PyType_WatchCallback callback)`**

   Register *callback* as a type watcher. Return a non-negative integer ID
   which must be passed to future calls to `PyType_Watch`. In case of
   error (e.g. no more watcher IDs available), return `-1` and set an
   exception.

   In free-threaded builds, `PyType_AddWatcher` is not thread-safe,
   so it must be called at start up (before spawning the first thread).

   New in version 3.12

**`int PyType_ClearWatcher(int watcher_id)`**

   Clear watcher identified by *watcher_id* (previously returned from
   `PyType_AddWatcher`). Return `0` on success, `-1` on error (e.g.
   if *watcher_id* was never registered.)

   An extension should never call `PyType_ClearWatcher` with a *watcher_id*
   that was not returned to it by a previous call to
   `PyType_AddWatcher`.

   New in version 3.12

**`int PyType_Watch(int watcher_id, PyObject *type)`**

   Mark *type* as watched. The callback granted *watcher_id* by
   `PyType_AddWatcher` will be called whenever
   `PyType_Modified` reports a change to *type*. (The callback may be
   called only once for a series of consecutive modifications to *type*, if
   `_PyType_Lookup` is not called on *type* between the modifications;
   this is an implementation detail and subject to change.)

   The callback is also invoked when a watched heap type is deallocated.

   An extension should never call `PyType_Watch` with a *watcher_id* that was
   not returned to it by a previous call to `PyType_AddWatcher`.

   New in version 3.12

   Changed in version 3.15
      The callback is now also invoked when a watched heap type is deallocated.

**`int PyType_Unwatch(int watcher_id, PyObject *type)`**

   Mark *type* as not watched. This undoes a previous call to
   `PyType_Watch`. *type* must not be `NULL`.

   An extension should never call this function with a *watcher_id* that was
   not returned to it by a previous call to `PyType_AddWatcher`.

   On success, this function returns `0`. On failure, this function returns
   `-1` with an exception set.

   New in version 3.12

**`int (*PyType_WatchCallback)(PyObject *type)`**

   Type of a type-watcher callback function.

   The callback must not modify *type* or cause `PyType_Modified` to be
   called on *type* or any type in its MRO; violating this rule could cause
   infinite recursion.

   The callback may be called during type deallocation. In this case, the type
   object is temporarily resurrected (its reference count is at least 1) and all
   its attributes are still valid. However, the callback should not store new
   strong references to the type, as this would resurrect the object and prevent
   its deallocation.

   New in version 3.12

   Changed in version 3.15
      The callback may now be called during deallocation of a watched heap type.

**`int PyType_HasFeature(PyTypeObject *o, int feature)`**

   Return non-zero if the type object *o* sets the feature *feature*.
   Type features are denoted by single bit flags.

**`int PyType_FastSubclass(PyTypeObject *type, int flag)`**

   Return non-zero if the type object *type* sets the subclass flag *flag*.
   Subclass flags are denoted by
   `Py_TPFLAGS_*_SUBCLASS`.
   This function is used by many `_Check` functions for common types.

   **See also:**
       `PyObject_TypeCheck`, which is used as a slower alternative in
       `_Check` functions for types that don't come with subclass flags.

**`int PyType_IS_GC(PyTypeObject *o)`**

   Return true if the type object includes support for the cycle detector; this
   tests the type flag `Py_TPFLAGS_HAVE_GC`.

**`int PyType_IsSubtype(PyTypeObject *a, PyTypeObject *b)`**

   Return true if *a* is a subtype of *b*.

   This function only checks for actual subtypes, which means that
   `type.__subclasscheck__` is not called on *b*.  Call
   `PyObject_IsSubclass` to do the same check that `issubclass`
   would do.

**`PyObject* PyType_GenericAlloc(PyTypeObject *type, Py_ssize_t nitems)`**

   Generic handler for the `PyTypeObject.tp_alloc` slot of a type
   object.  Uses Python's default memory allocation mechanism to allocate memory
   for a new instance, zeros the memory, then initializes the memory as if by
   calling `PyObject_Init` or `PyObject_InitVar`.

   Do not call this directly to allocate memory for an object; call the type's
   `PyTypeObject.tp_alloc` slot instead.

   For types that support garbage collection (i.e., the
   `Py_TPFLAGS_HAVE_GC` flag is set), this function behaves like
   `PyObject_GC_New` or `PyObject_GC_NewVar` (except the
   memory is guaranteed to be zeroed before initialization), and should be
   paired with `PyObject_GC_Del` in `PyTypeObject.tp_free`.
   Otherwise, it behaves like `PyObject_New` or
   `PyObject_NewVar` (except the memory is guaranteed to be zeroed
   before initialization) and should be paired with `PyObject_Free` in
   `PyTypeObject.tp_free`.

**`PyObject* PyType_GenericNew(PyTypeObject *type, PyObject *args, PyObject *kwds)`**

   Generic handler for the `PyTypeObject.tp_new` slot of a type
   object.  Creates a new instance using the type's
   `PyTypeObject.tp_alloc` slot and returns the resulting object.

**`int PyType_Ready(PyTypeObject *type)`**

   Finalize a type object.  This should be called on all type objects to finish
   their initialization.  This function is responsible for adding inherited slots
   from a type's base class.  Return `0` on success, or return `-1` and sets an
   exception on error.

   **Note:**
       If some of the base classes implements the GC protocol and the provided
       type does not include the `Py_TPFLAGS_HAVE_GC` in its flags, then
       the GC protocol will be automatically implemented from its parents. On
       the contrary, if the type being created does include
       `Py_TPFLAGS_HAVE_GC` in its flags then it **must** implement the
       GC protocol itself by at least implementing the
       `PyTypeObject.tp_traverse` handle.

**`PyObject* PyType_GetName(PyTypeObject *type)`**

   Return the type's name. Equivalent to getting the type's
   `type.__name__` attribute.

   New in version 3.11

**`PyObject* PyType_GetQualName(PyTypeObject *type)`**

   Return the type's qualified name. Equivalent to getting the
   type's `type.__qualname__` attribute.

   New in version 3.11

**`PyObject* PyType_GetFullyQualifiedName(PyTypeObject *type)`**

   Return the type's fully qualified name. Equivalent to
   `f"{type.__module__}.{type.__qualname__}"`, or `type.__qualname__`
   if `type.__module__` is not a string or is equal to `"builtins"`.

   New in version 3.13

**`PyObject* PyType_GetModuleName(PyTypeObject *type)`**

   Return the type's module name. Equivalent to getting the
   `type.__module__` attribute.

   New in version 3.13

**`void* PyType_GetSlot(PyTypeObject *type, int slot)`**

   Return the function pointer stored in the given slot. If the
   result is `NULL`, this indicates that either the slot is `NULL`,
   or that the function was called with invalid parameters.
   Callers will typically cast the result pointer into the appropriate
   function type.

   See `PyType_Slot.slot` for possible values of the *slot* argument.

   New in version 3.4

   Changed in version 3.10
      `PyType_GetSlot` can now accept all types.
      Previously, it was limited to `heap types`.

**`PyObject* PyType_GetModule(PyTypeObject *type)`**

   Return the module object associated with the given type when the type was
   created using `PyType_FromModuleAndSpec`.

   The returned reference is `borrowed` from *type*,
   and will be valid as long as you hold a reference to *type*.
   Do not release it with `Py_DECREF` or similar.

   If no module is associated with the given type, sets `TypeError`
   and returns `NULL`.

   This function is usually used to get the module in which a method is defined.
   Note that in such a method, `PyType_GetModule(Py_TYPE(self))`
   may not return the intended result.
   `Py_TYPE(self)` may be a *subclass* of the intended class, and subclasses
   are not necessarily defined in the same module as their superclass.
   See `PyCMethod` to get the class that defines the method.
   See `PyType_GetModuleByToken` for cases when `PyCMethod`
   cannot be used.

   New in version 3.9

**`void* PyType_GetModuleState(PyTypeObject *type)`**

   Return the state of the module object associated with the given type.
   This is a shortcut for calling `PyModule_GetState()` on the result
   of `PyType_GetModule`.

   If no module is associated with the given type, sets `TypeError`
   and returns `NULL`.

   If the *type* has an associated module but its state is `NULL`,
   returns `NULL` without setting an exception.

   New in version 3.9

**`PyObject* PyType_GetModuleByToken(PyTypeObject *type, const void *mod_token)`**

   Find the first superclass whose module has the given
   `module token`, and return that module.

   If no module is found, raises a `TypeError` and returns `NULL`.

   This function is intended to be used together with
   `PyModule_GetState()` to get module state from slot methods (such as
   `PyTypeObject.tp_init` or `PyNumberMethods.nb_add`)
   and other places where a method's defining class cannot be passed using the
   `PyCMethod` calling convention.

   New in version 3.15

**`PyObject* PyType_GetModuleByDef(PyTypeObject *type, struct PyModuleDef *def)`**

   Find the first superclass whose module was created from the given
   `PyModuleDef` *def*, or whose `module token`
   is equal to *def*, and return that module.

   Note that modules created from a `PyModuleDef` always have their
   token set to the `PyModuleDef`'s address.
   In other words, this function is equivalent to
   `PyType_GetModuleByToken`, except that it:

   - returns a borrowed reference, and
   - has a non-`void*` argument type (which is a cosmetic difference in C).

   The returned reference is `borrowed` from *type*,
   and will be valid as long as you hold a reference to *type*.
   Do not release it with `Py_DECREF` or similar.

   New in version 3.11

**`int PyType_GetBaseByToken(PyTypeObject *type, void *tp_token, PyTypeObject **result)`**

   Find the first superclass in *type*'s `method resolution order` whose
   `Py_tp_token` token is equal to *tp_token*.

   * If found, set *\*result* to a new `strong reference`
     to it and return `1`.
   * If not found, set *\*result* to `NULL` and return `0`.
   * On error, set *\*result* to `NULL` and return `-1` with an
     exception set.

   The *result* argument may be `NULL`, in which case *\*result* is not set.
   Use this if you need only the return value.

   The *tp_token* argument may not be `NULL`.

   New in version 3.14

**`int PyUnstable_Type_AssignVersionTag(PyTypeObject *type)`**

   Attempt to assign a version tag to the given type.

   Returns 1 if the type already had a valid version tag or a new one was
   assigned, or 0 if a new tag could not be assigned.

   New in version 3.12

**`int PyType_SUPPORTS_WEAKREFS(PyTypeObject *type)`**

   Return true if instances of *type* support creating weak references, false
   otherwise. This function always succeeds. *type* must not be `NULL`.

   **See also:**
      * `weakrefobjects`
      * `weakref`

---
Source: Python documentation, https://docs.python.org/3/c-api/type.html. Licence: PSF License 2, examples 0BSD.
