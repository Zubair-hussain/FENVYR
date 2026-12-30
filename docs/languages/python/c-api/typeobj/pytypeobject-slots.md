# Type Object Structures: PyTypeObject Slots

Each slot has a section describing inheritance.  If `PyType_Ready`
may set a value when the field is set to `NULL` then there will also be
a "Default" section.  (Note that many fields set on `PyBaseObject_Type`
and `PyType_Type` effectively act as defaults.)

**`const char* PyTypeObject.tp_name`**

   See `Py_tp_name` for the corresponding
   `Slot ID`.

   Pointer to a NUL-terminated string containing the name of the type. For types
   that are accessible as module globals, the string should be the full module
   name, followed by a dot, followed by the type name; for built-in types, it
   should be just the type name.  If the module is a submodule of a package, the
   full package name is part of the full module name.  For example, a type named
   `T` defined in module `M` in subpackage `Q` in package `P`
   should have the `PyTypeObject.tp_name` initializer `"P.Q.M.T"`.

   For `dynamically allocated type objects`,
   this should just be the type name, and
   the module name explicitly stored in the type dict as the value for key
   `'__module__'`.

   For `statically allocated type objects`,
   the *tp_name* field should contain a dot.
   Everything before the last dot is made accessible as the `type.__module__`
   attribute, and everything after the last dot is made accessible as the
   `type.__name__` attribute.

   If no dot is present, the entire `PyTypeObject.tp_name` field is made accessible as the
   `type.__name__` attribute, and the `type.__module__` attribute is undefined
   (unless explicitly set in the dictionary, as explained above).  This means your
   type will be impossible to pickle.  Additionally, it will not be listed in
   module documentations created with pydoc.

   This field must not be `NULL`.  It is the only required field
   in `PyTypeObject` (other than potentially
   `PyTypeObject.tp_itemsize`).

   **Inheritance:**

   This field is not inherited by subtypes.

**`Py_ssize_t PyTypeObject.tp_basicsize`**

              Py_ssize_t PyTypeObject.tp_itemsize

   These fields allow calculating the size in bytes of instances of the type.

   See `Py_tp_basicsize`, `Py_tp_extra_basicsize` and
   `Py_tp_itemsize` for the corresponding
   `Slot IDs`.

   There are two kinds of types: types with fixed-length instances have a zero
   `tp_itemsize` field, types with variable-length instances have a non-zero
   `tp_itemsize` field.  For a type with fixed-length instances, all
   instances have the same size, given in `tp_basicsize`.
   (Exceptions to this rule can be made using
   `PyUnstable_Object_GC_NewWithExtraData`.)

   For a type with variable-length instances, the instances must have an
   `PyVarObject.ob_size` field, and the instance size is
   `tp_basicsize` plus N times `tp_itemsize`,
   where N is the "length" of the object.

   Functions like `PyObject_NewVar` will take the value of N as an
   argument, and store in the instance's `PyVarObject.ob_size` field.
   Note that the `PyVarObject.ob_size` field may later be used for
   other purposes. For example, `int` instances use the bits of
   `PyVarObject.ob_size` in an implementation-defined
   way; the underlying storage and its size should be accessed using
   `PyLong_Export`.

   **Note:**

      The `PyVarObject.ob_size` field should be accessed using
      the `Py_SIZE()` and `Py_SET_SIZE()` macros.

   Also, the presence of an `PyVarObject.ob_size` field in the
   instance layout doesn't mean that the instance structure is variable-length.
   For example, the `list` type has fixed-length instances, yet those
   instances have a `PyVarObject.ob_size` field.
   (As with `int`, avoid reading lists' `ob_size` directly.
   Call `PyList_Size` instead.)

   The `tp_basicsize` includes size needed for data of the type's
   `PyTypeObject.tp_base`, plus any extra data needed
   by each instance.

   The  correct way to set `tp_basicsize` is to use the
   `sizeof` operator on the struct used to declare the instance layout.
   This struct must include the struct used to declare the base type.
   In other words, `tp_basicsize` must be greater than or equal
   to the base's `tp_basicsize`.

   Since every type is a subtype of `object`, this struct must
   include `PyObject` or `PyVarObject` (depending on
   whether `PyVarObject.ob_size` should be included). These are
   usually defined by the macro `PyObject_HEAD` or
   `PyObject_VAR_HEAD`, respectively.

   The basic size does not include the GC header size, as that header is not
   part of `PyObject_HEAD`.

   For cases where struct used to declare the base type is unknown,
   see `PyType_Spec.basicsize` and `PyType_FromMetaclass`.

   Notes about alignment:

   - `tp_basicsize` must be a multiple of `_Alignof(PyObject)`.
     When using `sizeof` on a `struct` that includes
     `PyObject_HEAD`, as recommended, the compiler ensures this.
     When not using a C `struct`, or when using compiler
     extensions like `__attribute__((packed))`, it is up to you.
   - If the variable items require a particular alignment,
     `tp_basicsize` and `tp_itemsize` must each be a
     multiple of that alignment.
     For example, if a type's variable part stores a `double`, it is
     your responsibility that both fields are a multiple of
     `_Alignof(double)`.

   **Inheritance:**

   These fields are inherited separately by subtypes.
   (That is, if the field is set to zero, `PyType_Ready` will copy
   the value from the base type, indicating that the instances do not
   need additional storage.)

   If the base type has a non-zero `PyTypeObject.tp_itemsize`, it is generally not safe to set
   `PyTypeObject.tp_itemsize` to a different non-zero value in a subtype (though this
   depends on the implementation of the base type).

**`destructor PyTypeObject.tp_dealloc`**

   A pointer to the instance destructor function.  The function signature is:

```python
void tp_dealloc(PyObject *self);
```

   The destructor function should remove all references which the instance owns
   (e.g., call `Py_CLEAR`), free all memory buffers owned by the
   instance, and call the type's `PyTypeObject.tp_free` function to
   free the object itself.

   If you may call functions that may set the error indicator, you must use
   `PyErr_GetRaisedException` and `PyErr_SetRaisedException`
   to ensure you don't clobber a preexisting error indicator (the deallocation
   could have occurred while processing a different error):

```c
static void
foo_dealloc(foo_object *self)
{
    PyObject *et, *ev, *etb;
    PyObject *exc = PyErr_GetRaisedException();
    ...
    PyErr_SetRaisedException(exc);
}
```

   The dealloc handler itself must not raise an exception; if it hits an error
   case it should call `PyErr_FormatUnraisable` to log (and clear) an
   unraisable exception.

   No guarantees are made about when an object is destroyed, except:

   * Python will destroy an object immediately or some time after the final
     reference to the object is deleted, unless its finalizer
     (`PyTypeObject.tp_finalize`) subsequently resurrects the
     object.
   * An object will not be destroyed while it is being automatically finalized
     (`PyTypeObject.tp_finalize`) or automatically cleared
     (`PyTypeObject.tp_clear`).

   CPython currently destroys an object immediately from `Py_DECREF`
   when the new reference count is zero, but this may change in a future
   version.

   It is recommended to call `PyObject_CallFinalizerFromDealloc` at the
   beginning of `tp_dealloc` to guarantee that the object is always
   finalized before destruction.

   If the type supports garbage collection (the `Py_TPFLAGS_HAVE_GC`
   flag is set), the destructor should call `PyObject_GC_UnTrack`
   before clearing any member fields.

   It is permissible to call `PyTypeObject.tp_clear` from
   `tp_dealloc` to reduce code duplication and to guarantee that the
   object is always cleared before destruction.  Beware that
   `tp_clear` might have already been called.

   If the type is heap allocated (`Py_TPFLAGS_HEAPTYPE`), the
   deallocator should release the owned reference to its type object (via
   `Py_DECREF`) after calling the type deallocator.  See the example
   code below.:

```python
static void
foo_dealloc(PyObject *op)
{
   foo_object *self = (foo_object *) op;
   PyObject_GC_UnTrack(self);
   Py_CLEAR(self->ref);
   Py_TYPE(self)->tp_free(self);
}
```

   `tp_dealloc` must leave the exception status unchanged.  If it
   needs to call something that might raise an exception, the exception state
   must be backed up first and restored later (after logging any exceptions
   with `PyErr_WriteUnraisable`).

   Example:

```python
static void
foo_dealloc(PyObject *self)
{
    PyObject *exc = PyErr_GetRaisedException();

    if (PyObject_CallFinalizerFromDealloc(self) < 0) {
        // self was resurrected.
        goto done;
    }

    PyTypeObject *tp = Py_TYPE(self);

    if (tp->tp_flags & Py_TPFLAGS_HAVE_GC) {
        PyObject_GC_UnTrack(self);
    }

    // Optional, but convenient to avoid code duplication.
    if (tp->tp_clear && tp->tp_clear(self) < 0) {
        PyErr_WriteUnraisable(self);
    }

    // Any additional destruction goes here.

    tp->tp_free(self);
    self = NULL;  // In case PyErr_WriteUnraisable() is called below.

    if (tp->tp_flags & Py_TPFLAGS_HEAPTYPE) {
        Py_CLEAR(tp);
    }

done:
    // Optional, if something was called that might have raised an
    // exception.
    if (PyErr_Occurred()) {
        PyErr_WriteUnraisable(self);
    }
    PyErr_SetRaisedException(exc);
}
```

   `tp_dealloc` may be called from
   any Python thread, not just the thread which created the object (if the
   object becomes part of a refcount cycle, that cycle might be collected by
   a garbage collection on any thread).  This is not a problem for Python
   API calls, since the thread on which `tp_dealloc` is called
   with an `attached thread state`.  However, if the object being
   destroyed in turn destroys objects from some other C library, care
   should be taken to ensure that destroying those objects on the thread
   which called `tp_dealloc` will not violate any assumptions of
   the library.

   **Inheritance:**

   This field is inherited by subtypes.

   **See also:**

      `life-cycle` for details about how this slot relates to other slots.

**`Py_ssize_t PyTypeObject.tp_vectorcall_offset`**

   An optional offset to a per-instance function that implements calling
   the object using the `vectorcall protocol`,
   a more efficient alternative
   of the simpler `PyTypeObject.tp_call`.

   This field is only used if the flag `Py_TPFLAGS_HAVE_VECTORCALL`
   is set. If so, this must be a positive integer containing the offset in the
   instance of a `vectorcallfunc` pointer.

   The *vectorcallfunc* pointer may be `NULL`, in which case the instance behaves
   as if `Py_TPFLAGS_HAVE_VECTORCALL` was not set: calling the instance
   falls back to `PyTypeObject.tp_call`.

   Any class that sets `Py_TPFLAGS_HAVE_VECTORCALL` must also set
   `PyTypeObject.tp_call` and make sure its behaviour is consistent
   with the *vectorcallfunc* function.
   This can be done by setting *tp_call* to `PyVectorcall_Call`.

   Changed in version 3.8

      Before version 3.8, this slot was named `tp_print`.
      In Python 2.x, it was used for printing to a file.
      In Python 3.0 to 3.7, it was unused.

   Changed in version 3.12

      Before version 3.12, it was not recommended for
      `mutable heap types` to implement the vectorcall
      protocol.
      When a user sets `object.__call__` in Python code, only *tp_call* is
      updated, likely making it inconsistent with the vectorcall function.
      Since 3.12, setting `__call__` will disable vectorcall optimization
      by clearing the `Py_TPFLAGS_HAVE_VECTORCALL` flag.

   **Inheritance:**

   This field is always inherited.
   However, the `Py_TPFLAGS_HAVE_VECTORCALL` flag is not
   always inherited. If it's not set, then the subclass won't use
   `vectorcall`, except when
   `PyVectorcall_Call` is explicitly called.

**`getattrfunc PyTypeObject.tp_getattr`**

   An optional pointer to the get-attribute-string function.

   This field is deprecated.  When it is defined, it should point to a function
   that acts the same as the `PyTypeObject.tp_getattro` function, but taking a C string
   instead of a Python string object to give the attribute name.

   **Inheritance:**

   Group: `PyTypeObject.tp_getattr`, `PyTypeObject.tp_getattro`

   This field is inherited by subtypes together with `PyTypeObject.tp_getattro`: a subtype
   inherits both `PyTypeObject.tp_getattr` and `PyTypeObject.tp_getattro` from its base type when
   the subtype's `PyTypeObject.tp_getattr` and `PyTypeObject.tp_getattro` are both `NULL`.

**`setattrfunc PyTypeObject.tp_setattr`**

   An optional pointer to the function for setting and deleting attributes.

   This field is deprecated.  When it is defined, it should point to a function
   that acts the same as the `PyTypeObject.tp_setattro` function, but taking a C string
   instead of a Python string object to give the attribute name.

   **Inheritance:**

   Group: `PyTypeObject.tp_setattr`, `PyTypeObject.tp_setattro`

   This field is inherited by subtypes together with `PyTypeObject.tp_setattro`: a subtype
   inherits both `PyTypeObject.tp_setattr` and `PyTypeObject.tp_setattro` from its base type when
   the subtype's `PyTypeObject.tp_setattr` and `PyTypeObject.tp_setattro` are both `NULL`.

**`PyAsyncMethods* PyTypeObject.tp_as_async`**

   Pointer to an additional structure that contains fields relevant only to
   objects which implement `awaitable` and `asynchronous iterator`
   protocols at the C-level.  See `async-structs` for details.

   New in version 3.5
      Formerly known as `tp_compare` and `tp_reserved`.

   **Inheritance:**

   The `PyTypeObject.tp_as_async` field is not inherited,
   but the contained fields are inherited individually.

**`reprfunc PyTypeObject.tp_repr`**

   An optional pointer to a function that implements the built-in function
   `repr`.

   The signature is the same as for `PyObject_Repr`:

```python
PyObject *tp_repr(PyObject *self);
```

   The function must return a string or a Unicode object.  Ideally,
   this function should return a string that, when passed to
   `eval`, given a suitable environment, returns an object with the
   same value.  If this is not feasible, it should return a string starting with
   `'<'` and ending with `'>'` from which both the type and the value of the
   object can be deduced.

   **Inheritance:**

   This field is inherited by subtypes.

   **Default:**

   When this field is not set, a string of the form `<%s object at %p>` is
   returned, where `%s` is replaced by the type name, and `%p` by the object's
   memory address.

**`PyNumberMethods* PyTypeObject.tp_as_number`**

   Pointer to an additional structure that contains fields relevant only to
   objects which implement the number protocol.  These fields are documented in
   `number-structs`.

   **Inheritance:**

   The `PyTypeObject.tp_as_number` field is not inherited, but the contained fields are
   inherited individually.

**`PySequenceMethods* PyTypeObject.tp_as_sequence`**

   Pointer to an additional structure that contains fields relevant only to
   objects which implement the sequence protocol.  These fields are documented
   in `sequence-structs`.

   **Inheritance:**

   The `PyTypeObject.tp_as_sequence` field is not inherited, but the contained fields
   are inherited individually.

**`PyMappingMethods* PyTypeObject.tp_as_mapping`**

   Pointer to an additional structure that contains fields relevant only to
   objects which implement the mapping protocol.  These fields are documented in
   `mapping-structs`.

   **Inheritance:**

   The `PyTypeObject.tp_as_mapping` field is not inherited, but the contained fields
   are inherited individually.

**`hashfunc PyTypeObject.tp_hash`**

   An optional pointer to a function that implements the built-in function
   `hash`.

   The signature is the same as for `PyObject_Hash`:

```python
Py_hash_t tp_hash(PyObject *);
```

   The value `-1` should not be returned as a
   normal return value; when an error occurs during the computation of the hash
   value, the function should set an exception and return `-1`.

   When this field is not set (*and* `PyTypeObject.tp_richcompare` is not set),
   an attempt to take the hash of the object raises `TypeError`.
   This is the same as setting it to `PyObject_HashNotImplemented`.

   This field can be set explicitly to `PyObject_HashNotImplemented` to
   block inheritance of the hash method from a parent type. This is interpreted
   as the equivalent of `__hash__ = None` at the Python level, causing
   `isinstance(o, collections.Hashable)` to correctly return `False`. Note
   that the converse is also true - setting `__hash__ = None` on a class at
   the Python level will result in the `tp_hash` slot being set to
   `PyObject_HashNotImplemented`.

   **Inheritance:**

   Group: `PyTypeObject.tp_hash`, `PyTypeObject.tp_richcompare`

   This field is inherited by subtypes together with
   `PyTypeObject.tp_richcompare`: a subtype inherits both of
   `PyTypeObject.tp_richcompare` and `PyTypeObject.tp_hash`, when the subtype's
   `PyTypeObject.tp_richcompare` and `PyTypeObject.tp_hash` are both `NULL`.

   **Default:**

   `PyBaseObject_Type` uses `PyObject_GenericHash`.

**`ternaryfunc PyTypeObject.tp_call`**

   An optional pointer to a function that implements calling the object.  This
   should be `NULL` if the object is not callable.  The signature is the same as
   for `PyObject_Call`:

```python
PyObject *tp_call(PyObject *self, PyObject *args, PyObject *kwargs);
```

   **Inheritance:**

   This field is inherited by subtypes.

**`reprfunc PyTypeObject.tp_str`**

   An optional pointer to a function that implements the built-in operation
   `str`.  (Note that `str` is a type now, and `str` calls the
   constructor for that type.  This constructor calls `PyObject_Str` to do
   the actual work, and `PyObject_Str` will call this handler.)

   The signature is the same as for `PyObject_Str`:

```python
PyObject *tp_str(PyObject *self);
```

   The function must return a string or a Unicode object.  It should be a "friendly" string
   representation of the object, as this is the representation that will be used,
   among other things, by the `print` function.

   **Inheritance:**

   This field is inherited by subtypes.

   **Default:**

   When this field is not set, `PyObject_Repr` is called to return a string
   representation.

**`getattrofunc PyTypeObject.tp_getattro`**

   An optional pointer to the get-attribute function.

   The signature is the same as for `PyObject_GetAttr`:

```python
PyObject *tp_getattro(PyObject *self, PyObject *attr);
```

   It is usually convenient to set this field to `PyObject_GenericGetAttr`,
   which implements the normal way of looking for object attributes.

   **Inheritance:**

   Group: `PyTypeObject.tp_getattr`, `PyTypeObject.tp_getattro`

   This field is inherited by subtypes together with `PyTypeObject.tp_getattr`: a subtype
   inherits both `PyTypeObject.tp_getattr` and `PyTypeObject.tp_getattro` from its base type when
   the subtype's `PyTypeObject.tp_getattr` and `PyTypeObject.tp_getattro` are both `NULL`.

   **Default:**

   `PyBaseObject_Type` uses `PyObject_GenericGetAttr`.

**`setattrofunc PyTypeObject.tp_setattro`**

   An optional pointer to the function for setting and deleting attributes.

   The signature is the same as for `PyObject_SetAttr`:

```python
int tp_setattro(PyObject *self, PyObject *attr, PyObject *value);
```

   In addition, setting *value* to `NULL` to delete an attribute must be
   supported.  It is usually convenient to set this field to
   `PyObject_GenericSetAttr`, which implements the normal
   way of setting object attributes.

   **Inheritance:**

   Group: `PyTypeObject.tp_setattr`, `PyTypeObject.tp_setattro`

   This field is inherited by subtypes together with `PyTypeObject.tp_setattr`: a subtype
   inherits both `PyTypeObject.tp_setattr` and `PyTypeObject.tp_setattro` from its base type when
   the subtype's `PyTypeObject.tp_setattr` and `PyTypeObject.tp_setattro` are both `NULL`.

   **Default:**

   `PyBaseObject_Type` uses `PyObject_GenericSetAttr`.

**`PyBufferProcs* PyTypeObject.tp_as_buffer`**

   Pointer to an additional structure that contains fields relevant only to objects
   which implement the buffer interface.  These fields are documented in
   `buffer-structs`.

   **Inheritance:**

   The `PyTypeObject.tp_as_buffer` field is not inherited,
   but the contained fields are inherited individually.

**`unsigned long PyTypeObject.tp_flags`**

   See `Py_tp_flags` for the corresponding
   `Slot ID`.

   This field is a bit mask of various flags.  Some flags indicate variant
   semantics for certain situations; others are used to indicate that certain
   fields in the type object (or in the extension structures referenced via
   `PyTypeObject.tp_as_number`, `PyTypeObject.tp_as_sequence`, `PyTypeObject.tp_as_mapping`, and
   `PyTypeObject.tp_as_buffer`) that were historically not always present are valid; if
   such a flag bit is clear, the type fields it guards must not be accessed and
   must be considered to have a zero or `NULL` value instead.

   **Inheritance:**

   Inheritance of this field is complicated.  Most flag bits are inherited
   individually, i.e. if the base type has a flag bit set, the subtype inherits
   this flag bit.  The flag bits that pertain to extension structures are strictly
   inherited if the extension structure is inherited, i.e. the base type's value of
   the flag bit is copied into the subtype together with a pointer to the extension
   structure.  The `Py_TPFLAGS_HAVE_GC` flag bit is inherited together with
   the `PyTypeObject.tp_traverse` and `PyTypeObject.tp_clear` fields, i.e. if the
   `Py_TPFLAGS_HAVE_GC` flag bit is clear in the subtype and the
   `PyTypeObject.tp_traverse` and `PyTypeObject.tp_clear` fields in the subtype exist and have
   `NULL` values.

   **Default:**

   `PyBaseObject_Type` uses
   `Py_TPFLAGS_DEFAULT | Py_TPFLAGS_BASETYPE`.

   **Bit Masks:**

   The following bit masks are currently defined; these can be ORed together using
   the `|` operator to form the value of the `PyTypeObject.tp_flags` field.  The macro
   `PyType_HasFeature` takes a type and a flags value, *tp* and *f*, and
   checks whether `tp->tp_flags & f` is non-zero.

   **`Py_TPFLAGS_HEAPTYPE`**

      This bit is set when the type object itself is allocated on the heap, for
      example, types created dynamically using `PyType_FromSpec`.  In this
      case, the `PyObject.ob_type` field of its instances is considered a reference to
      the type, and the type object is INCREF'ed when a new instance is created, and
      DECREF'ed when an instance is destroyed (this does not apply to instances of
      subtypes; only the type referenced by the instance's ob_type gets INCREF'ed or
      DECREF'ed). Heap types should also `support garbage collection`
      as they can form a reference cycle with their own module object.

      **Inheritance:**

      ???

   **`Py_TPFLAGS_BASETYPE`**

      This bit is set when the type can be used as the base type of another type.  If
      this bit is clear, the type cannot be subtyped (similar to a "final" class in
      Java).

      **Inheritance:**

      ???

   **`Py_TPFLAGS_READY`**

      This bit is set when the type object has been fully initialized by
      `PyType_Ready`.

      **Inheritance:**

      ???

   **`Py_TPFLAGS_READYING`**

      This bit is set while `PyType_Ready` is in the process of initializing
      the type object.

      **Inheritance:**

      ???

   **`Py_TPFLAGS_HAVE_GC`**

      This bit is set when the object supports garbage collection.  If this bit
      is set, memory for new instances (see `PyTypeObject.tp_alloc`)
      must be allocated using `PyObject_GC_New` or
      `PyType_GenericAlloc` and deallocated (see
      `PyTypeObject.tp_free`) using `PyObject_GC_Del`.  More
      information in section `supporting-cycle-detection`.

      **Inheritance:**

      Group: `Py_TPFLAGS_HAVE_GC`, `PyTypeObject.tp_traverse`, `PyTypeObject.tp_clear`

      The `Py_TPFLAGS_HAVE_GC` flag bit is inherited
      together with the `PyTypeObject.tp_traverse` and `PyTypeObject.tp_clear`
      fields, i.e.  if the `Py_TPFLAGS_HAVE_GC` flag bit is
      clear in the subtype and the `PyTypeObject.tp_traverse` and
      `PyTypeObject.tp_clear` fields in the subtype exist and have `NULL`
      values.

   **`Py_TPFLAGS_DEFAULT`**

      This is a bitmask of all the bits that pertain to the existence of certain
      fields in the type object and its extension structures. Currently, it includes
      the following bits: `Py_TPFLAGS_HAVE_STACKLESS_EXTENSION`.

      **Inheritance:**

      ???

   **`Py_TPFLAGS_METHOD_DESCRIPTOR`**

      This bit indicates that objects behave like unbound methods.

      If this flag is set for `type(meth)`, then:

      - `meth.__get__(obj, cls)(*args, **kwds)` (with `obj` not None)
        must be equivalent to `meth(obj, *args, **kwds)`.

      - `meth.__get__(None, cls)(*args, **kwds)`
        must be equivalent to `meth(*args, **kwds)`.

      This flag enables an optimization for typical method calls like
      `obj.meth()`: it avoids creating a temporary "bound method" object for
      `obj.meth`.

      New in version 3.8

      **Inheritance:**

      This flag is never inherited by types without the
      `Py_TPFLAGS_IMMUTABLETYPE` flag set.  For extension types, it is
      inherited whenever `PyTypeObject.tp_descr_get` is inherited.

   **`Py_TPFLAGS_MANAGED_DICT`**

      This bit indicates that instances of the class have a `object.__dict__`
      attribute, and that the space for the dictionary is managed by the VM.

      If this flag is set, `Py_TPFLAGS_HAVE_GC` must also be set.

      The type traverse function must call `PyObject_VisitManagedDict`
      and its clear function must call `PyObject_ClearManagedDict`.

      New in version 3.12

      **Inheritance:**

      This flag is inherited unless the
      `PyTypeObject.tp_dictoffset` field is set in a superclass.

   **`Py_TPFLAGS_MANAGED_WEAKREF`**

      This bit indicates that instances of the class should be weakly
      referenceable.

      If this flag is set, `Py_TPFLAGS_HAVE_GC` must also be set.

      New in version 3.12

      **Inheritance:**

      This flag is inherited unless the
      `PyTypeObject.tp_weaklistoffset` field is set in a superclass.

   **`Py_TPFLAGS_PREHEADER`**

      These bits indicate that the VM will manage some fields by storing them
      before the object. Currently, this macro is equivalent to
      `Py_TPFLAGS_MANAGED_DICT | Py_TPFLAGS_MANAGED_WEAKREF`.

      This macro value relies on the implementation of the VM, so its value is not
      stable and may change in a future version. Prefer using individual
      flags instead.

      New in version 3.12

   **`Py_TPFLAGS_ITEMS_AT_END`**

      Only usable with variable-size types, i.e. ones with non-zero
      `PyTypeObject.tp_itemsize`.

      Indicates that the variable-sized portion of an instance of this type is
      at the end of the instance's memory area, at an offset of
      `Py_TYPE(obj)->tp_basicsize` (which may be different in each
      subclass).

      When setting this flag, be sure that all superclasses either
      use this memory layout, or are not variable-sized.
      Python does not check this.

      New in version 3.12

      **Inheritance:**

      This flag is inherited.

   **`Py_TPFLAGS_LONG_SUBCLASS`**

   **`Py_TPFLAGS_LIST_SUBCLASS`**

   **`Py_TPFLAGS_TUPLE_SUBCLASS`**

   **`Py_TPFLAGS_BYTES_SUBCLASS`**

   **`Py_TPFLAGS_UNICODE_SUBCLASS`**

   **`Py_TPFLAGS_DICT_SUBCLASS`**

   **`Py_TPFLAGS_BASE_EXC_SUBCLASS`**

   **`Py_TPFLAGS_TYPE_SUBCLASS`**

      Functions such as `PyLong_Check` will call `PyType_FastSubclass`
      with one of these flags to quickly determine if a type is a subclass
      of a built-in type; such specific checks are faster than a generic
      check, like `PyObject_IsInstance`. Custom types that inherit
      from built-ins should have their `PyTypeObject.tp_flags`
      set appropriately, or the code that interacts with such types
      will behave differently depending on what kind of check is used.

   **`Py_TPFLAGS_HAVE_FINALIZE`**

      This bit is set when the `PyTypeObject.tp_finalize` slot is present in the
      type structure.

      New in version 3.4

      Deprecated since version 3.8
         This flag isn't necessary anymore, as the interpreter assumes the
         `PyTypeObject.tp_finalize` slot is always present in the
         type structure.

   **`_Py_TPFLAGS_HAVE_VECTORCALL`**

   **`Py_TPFLAGS_HAVE_VECTORCALL`**

      This bit is set when the class implements
      the `vectorcall protocol`.
      See `PyTypeObject.tp_vectorcall_offset` for details.

      **Inheritance:**

      This bit is inherited if `PyTypeObject.tp_call` is also
      inherited.

      New in version 3.8 as `_Py_TPFLAGS_HAVE_VECTORCALL`

      Changed in version 3.9

         Renamed to the current name, without the leading underscore.
         The old provisional name is `soft deprecated`.

      Changed in version 3.12

         This flag is now removed from a class when the class's
         `object.__call__` method is reassigned.

         This flag can now be inherited by mutable classes.

   **`Py_TPFLAGS_IMMUTABLETYPE`**

      This bit is set for type objects that are immutable: type attributes cannot be set nor deleted.

      `PyType_Ready` automatically applies this flag to
      `static types`.

      **Inheritance:**

      This flag is not inherited.

      New in version 3.10

   **`Py_TPFLAGS_DISALLOW_INSTANTIATION`**

      Disallow creating instances of the type: set
      `PyTypeObject.tp_new` to NULL and don't create the `__new__`
      key in the type dictionary.

      The flag must be set before creating the type, not after. For example, it
      must be set before `PyType_Ready` is called on the type.

      The flag is set automatically on `static types` if
      `PyTypeObject.tp_base` is NULL or `&PyBaseObject_Type` and
      `PyTypeObject.tp_new` is NULL.

      **Inheritance:**

      This flag is not inherited.
      However, subclasses will not be instantiable unless they provide a
      non-NULL `PyTypeObject.tp_new` (which is only possible
      via the C API).

      **Note:**

         To disallow instantiating a class directly but allow instantiating
         its subclasses (e.g. for an `abstract base class`),
         do not use this flag.
         Instead, make `PyTypeObject.tp_new` only succeed for
         subclasses.

      New in version 3.10

   **`Py_TPFLAGS_MAPPING`**

      This bit indicates that instances of the class may match mapping patterns
      when used as the subject of a `match` block. It is automatically
      set when registering or subclassing `collections.abc.Mapping`, and
      unset when registering `collections.abc.Sequence`.

      **Note:**

         `Py_TPFLAGS_MAPPING` and `Py_TPFLAGS_SEQUENCE` are
         mutually exclusive; it is an error to enable both flags simultaneously.

      **Inheritance:**

      This flag is inherited by types that do not already set
      `Py_TPFLAGS_SEQUENCE`.

      **See also:** `634` -- Structural Pattern Matching: Specification

      New in version 3.10

   **`Py_TPFLAGS_SEQUENCE`**

      This bit indicates that instances of the class may match sequence patterns
      when used as the subject of a `match` block. It is automatically
      set when registering or subclassing `collections.abc.Sequence`, and
      unset when registering `collections.abc.Mapping`.

      **Note:**

         `Py_TPFLAGS_MAPPING` and `Py_TPFLAGS_SEQUENCE` are
         mutually exclusive; it is an error to enable both flags simultaneously.

      **Inheritance:**

      This flag is inherited by types that do not already set
      `Py_TPFLAGS_MAPPING`.

      **See also:** `634` -- Structural Pattern Matching: Specification

      New in version 3.10

   **`Py_TPFLAGS_VALID_VERSION_TAG`**

      Internal. Do not set or unset this flag.
      To indicate that a class has changed call `PyType_Modified`

      **Warning:**
         This flag is present in header files, but is not be used.
         It will be removed in a future version of CPython

   **`Py_TPFLAGS_HAVE_VERSION_TAG`**

      This macro does nothing.
      Historically, this would indicate that the
      `PyTypeObject.tp_version_tag` field was available and
      initialized.

   **`Py_TPFLAGS_INLINE_VALUES`**

      This bit indicates that instances of this type will have an "inline values"
      array (containing the object's attributes) placed directly after the end
      of the object.

      This requires that `Py_TPFLAGS_HAVE_GC` is set.

      **Inheritance:**

      This flag is not inherited.

      New in version 3.13

   **`Py_TPFLAGS_IS_ABSTRACT`**

      This bit indicates that this is an abstract type and therefore cannot
      be instantiated.

      **Inheritance:**

      This flag is not inherited.

      **See also:**
         `abc`

   **`Py_TPFLAGS_HAVE_STACKLESS_EXTENSION`**

      Internal. Do not set or unset this flag.
      Historically, this was a reserved flag for use in Stackless Python.

      **Warning:**
            This flag is present in header files, but is not be used.
            This may be removed in a future version of CPython.

**`const char* PyTypeObject.tp_doc`**

   An optional pointer to a NUL-terminated C string giving the docstring for this
   type object.  This is exposed as the `type.__doc__` attribute on the
   type and instances of the type.

   **Inheritance:**

   This field is *not* inherited by subtypes.

**`traverseproc PyTypeObject.tp_traverse`**

   An optional pointer to a traversal function for the garbage collector.  This is
   only used if the `Py_TPFLAGS_HAVE_GC` flag bit is set.

   See `gc-traversal` for documentation.

   **Inheritance:**

   Group: `Py_TPFLAGS_HAVE_GC`, `PyTypeObject.tp_traverse`, `PyTypeObject.tp_clear`

   This field is inherited by subtypes together with `PyTypeObject.tp_clear` and the
   `Py_TPFLAGS_HAVE_GC` flag bit: the flag bit, `PyTypeObject.tp_traverse`, and
   `PyTypeObject.tp_clear` are all inherited from the base type if they are all zero in
   the subtype.

**`inquiry PyTypeObject.tp_clear`**

   An optional pointer to a clear function.  The signature is:

```python
int tp_clear(PyObject *);
```

   The purpose of this function is to break reference cycles that are causing a
   `cyclic isolate` so that the objects can be safely destroyed.  A
   cleared object is a partially destroyed object; the object is not obligated
   to satisfy design invariants held during normal use.

   `tp_clear` does not need to delete references to objects that
   can't participate in reference cycles, such as Python strings or Python
   integers.  However, it may be convenient to clear all references, and write
   the type's `PyTypeObject.tp_dealloc` function to invoke
   `tp_clear` to avoid code duplication.  (Beware that
   `tp_clear` might have already been called. Prefer calling
   idempotent functions like `Py_CLEAR`.)

   Any non-trivial cleanup should be performed in
   `PyTypeObject.tp_finalize` instead of `tp_clear`.

   **Note:**

      If `tp_clear` fails to break a reference cycle then the
      objects in the `cyclic isolate` may remain indefinitely
      uncollectable ("leak").  See `gc.garbage`.

   **Note:**

      Referents (direct and indirect) might have already been cleared; they are
      not guaranteed to be in a consistent state.

   **Note:**

      The `PyTypeObject.tp_clear` function can be called from any
      thread.

   **Note:**

      An object is not guaranteed to be automatically cleared before its
      destructor (`PyTypeObject.tp_dealloc`) is called.

   This function differs from the destructor
   (`PyTypeObject.tp_dealloc`) in the following ways:

   * The purpose of clearing an object is to remove references to other objects
     that might participate in a reference cycle.  The purpose of the
     destructor, on the other hand, is a superset: it must release *all*
     resources it owns, including references to objects that cannot participate
     in a reference cycle (e.g., integers) as well as the object's own memory
     (by calling `PyTypeObject.tp_free`).
   * When `tp_clear` is called, other objects might still hold
     references to the object being cleared.  Because of this,
     `tp_clear` must not deallocate the object's own memory
     (`PyTypeObject.tp_free`).  The destructor, on the other hand,
     is only called when no (strong) references exist, and as such, must
     safely destroy the object itself by deallocating it.
   * `tp_clear` might never be automatically called.  An object's
     destructor, on the other hand, will be automatically called some time
     after the object becomes unreachable (i.e., either there are no references
     to the object or the object is a member of a `cyclic isolate`).

   No guarantees are made about when, if, or how often Python automatically
   clears an object, except:

   * Python will not automatically clear an object if it is reachable, i.e.,
     there is a reference to it and it is not a member of a `cyclic
     isolate`.
   * Python will not automatically clear an object if it has not been
     automatically finalized (see `PyTypeObject.tp_finalize`).  (If
     the finalizer resurrected the object, the object may or may not be
     automatically finalized again before it is cleared.)
   * If an object is a member of a `cyclic isolate`, Python will not
     automatically clear it if any member of the cyclic isolate has not yet
     been automatically finalized (`PyTypeObject.tp_finalize`).
   * Python will not destroy an object until after any automatic calls to its
     `tp_clear` function have returned.  This ensures that the act
     of breaking a reference cycle does not invalidate the `self` pointer
     while `tp_clear` is still executing.
   * Python will not automatically call `tp_clear` multiple times
     concurrently.

   CPython currently only automatically clears objects as needed to break
   reference cycles in a `cyclic isolate`, but future versions might
   clear objects regularly before their destruction.

   Taken together, all `PyTypeObject.tp_clear` functions in the
   system must combine to break all reference cycles.  This is subtle, and if
   in any doubt supply a `PyTypeObject.tp_clear` function.  For
   example, the tuple type does not implement a
   `PyTypeObject.tp_clear` function, because it's possible to prove
   that no reference cycle can be composed entirely of tuples.  Therefore the
   `PyTypeObject.tp_clear` functions of other types are responsible
   for breaking any cycle containing a tuple.  This isn't immediately obvious,
   and there's rarely a good reason to avoid implementing
   `PyTypeObject.tp_clear`.

   Implementations of `PyTypeObject.tp_clear` should drop the instance's references to
   those of its members that may be Python objects, and set its pointers to those
   members to `NULL`, as in the following example:

```python
static int
local_clear(PyObject *op)
{
    localobject *self = (localobject *) op;
    Py_CLEAR(self->key);
    Py_CLEAR(self->args);
    Py_CLEAR(self->kw);
    Py_CLEAR(self->dict);
    return 0;
}
```

   The `Py_CLEAR` macro should be used, because clearing references is
   delicate:  the reference to the contained object must not be released
   (via `Py_DECREF`) until
   after the pointer to the contained object is set to `NULL`.  This is because
   releasing the reference may cause the contained object to become trash,
   triggering a chain of reclamation activity that may include invoking arbitrary
   Python code (due to finalizers, or weakref callbacks, associated with the
   contained object). If it's possible for such code to reference *self* again,
   it's important that the pointer to the contained object be `NULL` at that time,
   so that *self* knows the contained object can no longer be used.  The
   `Py_CLEAR` macro performs the operations in a safe order.

   If the `Py_TPFLAGS_MANAGED_DICT` bit is set in the
   `PyTypeObject.tp_flags` field, the clear function must call
   `PyObject_ClearManagedDict` like this:

```python
PyObject_ClearManagedDict((PyObject*)self);
```

   More information about Python's garbage collection scheme can be found in
   section `supporting-cycle-detection`.

   **Inheritance:**

   Group: `Py_TPFLAGS_HAVE_GC`, `PyTypeObject.tp_traverse`, `PyTypeObject.tp_clear`

   This field is inherited by subtypes together with `PyTypeObject.tp_traverse` and the
   `Py_TPFLAGS_HAVE_GC` flag bit: the flag bit, `PyTypeObject.tp_traverse`, and
   `PyTypeObject.tp_clear` are all inherited from the base type if they are all zero in
   the subtype.

   **See also:**

      `life-cycle` for details about how this slot relates to other slots.

**`richcmpfunc PyTypeObject.tp_richcompare`**

   An optional pointer to the rich comparison function, whose signature is:

```python
PyObject *tp_richcompare(PyObject *self, PyObject *other, int op);
```

   The first parameter is guaranteed to be an instance of the type
   that is defined by `PyTypeObject`.

   The function should return the result of the comparison (usually `Py_True`
   or `Py_False`).  If the comparison is undefined, it must return
   `Py_NotImplemented`, if another error occurred it must return `NULL` and
   set an exception condition.

   The following constants are defined to be used as the third argument for
   `PyTypeObject.tp_richcompare` and for `PyObject_RichCompare`:

   +--------------------+------------+
   | Constant           | Comparison |
   +====================+============+
   | .. c:macro:: Py_LT | `<`      |
   +--------------------+------------+
   | .. c:macro:: Py_LE | `<=`     |
   +--------------------+------------+
   | .. c:macro:: Py_EQ | `==`     |
   +--------------------+------------+
   | .. c:macro:: Py_NE | `!=`     |
   +--------------------+------------+
   | .. c:macro:: Py_GT | `>`      |
   +--------------------+------------+
   | .. c:macro:: Py_GE | `>=`     |
   +--------------------+------------+

   The following macro is defined to ease writing rich comparison functions:

   **`Py_RETURN_RICHCOMPARE(VAL_A, VAL_B, op)`**

      Return `Py_True` or `Py_False` from the function, depending on the
      result of a comparison.
      VAL_A and VAL_B must be orderable by C comparison operators (for example,
      they may be C ints or floats). The third argument specifies the requested
      operation, as for `PyObject_RichCompare`.

      The returned value is a new `strong reference`.

      On error, sets an exception and returns `NULL` from the function.

      New in version 3.7

   **Inheritance:**

   Group: `PyTypeObject.tp_hash`, `PyTypeObject.tp_richcompare`

   This field is inherited by subtypes together with `PyTypeObject.tp_hash`:
   a subtype inherits `PyTypeObject.tp_richcompare` and `PyTypeObject.tp_hash` when
   the subtype's `PyTypeObject.tp_richcompare` and `PyTypeObject.tp_hash` are both
   `NULL`.

   **Default:**

   `PyBaseObject_Type` provides a `PyTypeObject.tp_richcompare`
   implementation, which may be inherited.  However, if only
   `PyTypeObject.tp_hash` is defined, not even the inherited function is used
   and instances of the type will not be able to participate in any
   comparisons.

**`Py_ssize_t PyTypeObject.tp_weaklistoffset`**

   While this field is still supported, `Py_TPFLAGS_MANAGED_WEAKREF`
   should be used instead, if at all possible.

   If the instances of this type are weakly referenceable, this field is greater
   than zero and contains the offset in the instance structure of the weak
   reference list head (ignoring the GC header, if present); this offset is used by
   `PyObject_ClearWeakRefs` and the `PyWeakref_*` functions.  The
   instance structure needs to include a field of type `PyObject*` which is
   initialized to `NULL`.

   Do not confuse this field with `PyTypeObject.tp_weaklist`; that is the list head for
   weak references to the type object itself.

   It is an error to set both the `Py_TPFLAGS_MANAGED_WEAKREF` bit and
   `PyTypeObject.tp_weaklistoffset`.

   **Inheritance:**

   This field is inherited by subtypes, but see the rules listed below. A subtype
   may override this offset; this means that the subtype uses a different weak
   reference list head than the base type.  Since the list head is always found via
   `PyTypeObject.tp_weaklistoffset`, this should not be a problem.

   **Default:**

   If the `Py_TPFLAGS_MANAGED_WEAKREF` bit is set in the
   `PyTypeObject.tp_flags` field, then
   `PyTypeObject.tp_weaklistoffset` will be set to a negative value,
   to indicate that it is unsafe to use this field.

**`getiterfunc PyTypeObject.tp_iter`**

   An optional pointer to a function that returns an `iterator` for the
   object.  Its presence normally signals that the instances of this type are
   `iterable` (although sequences may be iterable without this function).

   This function has the same signature as `PyObject_GetIter`:

```python
PyObject *tp_iter(PyObject *self);
```

   **Inheritance:**

   This field is inherited by subtypes.

**`iternextfunc PyTypeObject.tp_iternext`**

   An optional pointer to a function that returns the next item in an
   `iterator`. The signature is:

```python
PyObject *tp_iternext(PyObject *self);
```

   When the iterator is `exhausted`, the `tp_iternext` function must
   return `NULL`; a `StopIteration` exception may or may not be set.
   When another error occurs, it must return `NULL` too.
   The presence of `tp_iternext` signals that the instances of this type are
   iterators.

   Iterator types should also define the `PyTypeObject.tp_iter` function, and that
   function should return the iterator instance itself (not a new iterator
   instance).

   This function has the same signature as `PyIter_Next`.

   **Inheritance:**

   This field is inherited by subtypes.

**`struct PyMethodDef* PyTypeObject.tp_methods`**

   An optional pointer to a static `NULL`-terminated array of `PyMethodDef`
   structures, declaring regular methods of this type.

   For each entry in the array, an entry is added to the type's dictionary (see
   `PyTypeObject.tp_dict` below) containing a method descriptor.

   **Inheritance:**

   This field is not inherited by subtypes (methods are inherited through a
   different mechanism).

**`struct PyMemberDef* PyTypeObject.tp_members`**

   An optional pointer to a static `NULL`-terminated array of `PyMemberDef`
   structures, declaring regular data members (fields or slots) of instances of
   this type.

   For each entry in the array, an entry is added to the type's dictionary (see
   `PyTypeObject.tp_dict` below) containing a member descriptor.

   **Inheritance:**

   This field is not inherited by subtypes (members are inherited through a
   different mechanism).

**`struct PyGetSetDef* PyTypeObject.tp_getset`**

   An optional pointer to a static `NULL`-terminated array of `PyGetSetDef`
   structures, declaring computed attributes of instances of this type.

   For each entry in the array, an entry is added to the type's dictionary (see
   `PyTypeObject.tp_dict` below) containing a getset descriptor.

   **Inheritance:**

   This field is not inherited by subtypes (computed attributes are inherited
   through a different mechanism).

**`PyTypeObject* PyTypeObject.tp_base`**

   An optional pointer to a base type from which type properties are inherited.  At
   this level, only single inheritance is supported; multiple inheritance require
   dynamically creating a type object by calling the metatype.

   For the corresponding slot ID, see `Py_tp_base`.

   **Note:**

       Slot initialization is subject to the rules of initializing globals.
       C99 requires the initializers to be "address constants".  Function
       designators like `PyType_GenericNew`, with implicit conversion
       to a pointer, are valid C99 address constants.

       However, the unary '&' operator applied to a non-static variable
       like `PyBaseObject_Type` is not required to produce an address
       constant.  Compilers may support this (gcc does), MSVC does not.
       Both compilers are strictly standard conforming in this particular
       behavior.

       Consequently, `PyTypeObject.tp_base` should be set in
       the extension module's init function.

   **Inheritance:**

   This field is not inherited by subtypes (obviously).

   **Default:**

   This field defaults to `&PyBaseObject_Type` (which to Python
   programmers is known as the type `object`).

**`PyObject* PyTypeObject.tp_dict`**

   The type's dictionary is stored here by `PyType_Ready`.

   This field should normally be initialized to `NULL` before PyType_Ready is
   called; it may also be initialized to a dictionary containing initial attributes
   for the type.  Once `PyType_Ready` has initialized the type, extra
   attributes for the type may be added to this dictionary only if they don't
   correspond to overloaded operations (like `object.__add__`).  Once
   initialization for the type has finished, this field should be
   treated as read-only.

   Some types may not store their dictionary in this slot.
   Use `PyType_GetDict` to retrieve the dictionary for an arbitrary
   type.

   Changed in version 3.12

      Internals detail: For static builtin types, this is always `NULL`.
      Instead, the dict for such types is stored on `PyInterpreterState`.
      Use `PyType_GetDict` to get the dict for an arbitrary type.

   **Inheritance:**

   This field is not inherited by subtypes (though the attributes defined in here
   are inherited through a different mechanism).

   **Default:**

   If this field is `NULL`, `PyType_Ready` will assign a new
   dictionary to it.

   **Warning:**

      It is not safe to use `PyDict_SetItem` on or otherwise modify
      `PyTypeObject.tp_dict` with the dictionary C-API.

**`descrgetfunc PyTypeObject.tp_descr_get`**

   An optional pointer to a "descriptor get" function.

   The function signature is:

```python
PyObject * tp_descr_get(PyObject *self, PyObject *obj, PyObject *type);
```

   **Inheritance:**

   This field is inherited by subtypes.

**`descrsetfunc PyTypeObject.tp_descr_set`**

   An optional pointer to a function for setting and deleting
   a descriptor's value.

   The function signature is:

```python
int tp_descr_set(PyObject *self, PyObject *obj, PyObject *value);
```

   The *value* argument is set to `NULL` to delete the value.

   **Inheritance:**

   This field is inherited by subtypes.

**`Py_ssize_t PyTypeObject.tp_dictoffset`**

   While this field is still supported, `Py_TPFLAGS_MANAGED_DICT` should be
   used instead, if at all possible.

   If the instances of this type have a dictionary containing instance variables,
   this field is non-zero and contains the offset in the instances of the type of
   the instance variable dictionary; this offset is used by
   `PyObject_GenericGetAttr`.

   Do not confuse this field with `PyTypeObject.tp_dict`; that is the dictionary for
   attributes of the type object itself.

   The value specifies the offset of the dictionary from the start of the instance structure.

   The `PyTypeObject.tp_dictoffset` should be regarded as write-only.
   To get the pointer to the dictionary call `PyObject_GenericGetDict`.
   Calling `PyObject_GenericGetDict` may need to allocate memory for the
   dictionary, so it is may be more efficient to call `PyObject_GetAttr`
   when accessing an attribute on the object.

   It is an error to set both the `Py_TPFLAGS_MANAGED_DICT` bit and
   `PyTypeObject.tp_dictoffset`.

   **Inheritance:**

   This field is inherited by subtypes. A subtype should not override this offset;
   doing so could be unsafe, if C code tries to access the dictionary at the
   previous offset.
   To properly support inheritance, use `Py_TPFLAGS_MANAGED_DICT`.

   **Default:**

   This slot has no default.  For `static types`, if the
   field is `NULL` then no `object.__dict__` gets created for instances.

   If the `Py_TPFLAGS_MANAGED_DICT` bit is set in the
   `PyTypeObject.tp_flags` field, then
   `PyTypeObject.tp_dictoffset` will be set to `-1`, to indicate
   that it is unsafe to use this field.

**`initproc PyTypeObject.tp_init`**

   An optional pointer to an instance initialization function.

   This function corresponds to the `object.__init__` method of classes.  Like
   `__init__`, it is possible to create an instance without calling
   `__init__`, and it is possible to reinitialize an instance by calling its
   `__init__` method again.

   The function signature is:

```python
int tp_init(PyObject *self, PyObject *args, PyObject *kwds);
```

   The self argument is the instance to be initialized; the *args* and *kwds*
   arguments represent positional and keyword arguments of the call to
   `object.__init__`.

   The `PyTypeObject.tp_init` function, if not `NULL`, is called when an instance is
   created normally by calling its type, after the type's `PyTypeObject.tp_new` function
   has returned an instance of the type.  If the `PyTypeObject.tp_new` function returns an
   instance of some other type that is not a subtype of the original type, no
   `PyTypeObject.tp_init` function is called; if `PyTypeObject.tp_new` returns an instance of a
   subtype of the original type, the subtype's `PyTypeObject.tp_init` is called.

   Returns `0` on success, `-1` and sets an exception on error.

   **Inheritance:**

   This field is inherited by subtypes.

   **Default:**

   For `static types` this field does not have a default.

**`allocfunc PyTypeObject.tp_alloc`**

   An optional pointer to an instance allocation function.

   The function signature is:

```python
PyObject *tp_alloc(PyTypeObject *self, Py_ssize_t nitems);
```

   **Inheritance:**

   Static subtypes inherit this slot, which will be
   `PyType_GenericAlloc` if inherited from `object`.

   `Heap subtypes` do not inherit this slot.

   **Default:**

   For heap subtypes, this field is always set to
   `PyType_GenericAlloc`.

   For static subtypes, this slot is inherited (see above).

**`newfunc PyTypeObject.tp_new`**

   An optional pointer to an instance creation function.

   The function signature is:

```python
PyObject *tp_new(PyTypeObject *subtype, PyObject *args, PyObject *kwds);
```

   The *subtype* argument is the type of the object being created; the *args* and
   *kwds* arguments represent positional and keyword arguments of the call to the
   type.  Note that *subtype* doesn't have to equal the type whose `PyTypeObject.tp_new`
   function is called; it may be a subtype of that type (but not an unrelated
   type).

   The `PyTypeObject.tp_new` function should call `subtype->tp_alloc(subtype, nitems)`
   to allocate space for the object, and then do only as much further
   initialization as is absolutely necessary.  Initialization that can safely be
   ignored or repeated should be placed in the `PyTypeObject.tp_init` handler.  A good
   rule of thumb is that for immutable types, all initialization should take place
   in `PyTypeObject.tp_new`, while for mutable types, most initialization should be
   deferred to `PyTypeObject.tp_init`.

   Set the `Py_TPFLAGS_DISALLOW_INSTANTIATION` flag to disallow creating
   instances of the type in Python.

   **Inheritance:**

   This field is inherited by subtypes, except it is not inherited by
   `static types` whose `PyTypeObject.tp_base`
   is `NULL` or `&PyBaseObject_Type`.

   **Default:**

   For `static types` this field has no default.
   This means if the slot is defined as `NULL`, the type cannot be called
   to create new instances; presumably there is some other way to create
   instances, like a factory function.

**`freefunc PyTypeObject.tp_free`**

   An optional pointer to an instance deallocation function.  Its signature is:

```python
void tp_free(void *self);
```

   This function must free the memory allocated by
   `PyTypeObject.tp_alloc`.

   **Inheritance:**

   Static subtypes inherit this slot, which will be `PyObject_Free` if
   inherited from `object`.  Exception: If the type supports garbage
   collection (i.e., the `Py_TPFLAGS_HAVE_GC` flag is set in
   `PyTypeObject.tp_flags`) and it would inherit
   `PyObject_Free`, then this slot is not inherited but instead defaults
   to `PyObject_GC_Del`.

   `Heap subtypes` do not inherit this slot.

   **Default:**

   For `heap subtypes`, this slot defaults to a deallocator suitable to match
   `PyType_GenericAlloc` and the value of the
   `Py_TPFLAGS_HAVE_GC` flag.

   For static subtypes, this slot is inherited (see above).

**`inquiry PyTypeObject.tp_is_gc`**

   An optional pointer to a function called by the garbage collector.

   The garbage collector needs to know whether a particular object is collectible
   or not.  Normally, it is sufficient to look at the object's type's
   `PyTypeObject.tp_flags` field, and check the `Py_TPFLAGS_HAVE_GC` flag bit.  But
   some types have a mixture of statically and dynamically allocated instances, and
   the statically allocated instances are not collectible.  Such types should
   define this function; it should return `1` for a collectible instance, and
   `0` for a non-collectible instance. The signature is:

```python
int tp_is_gc(PyObject *self);
```

   (The only example of this are types themselves.  The metatype,
   `PyType_Type`, defines this function to distinguish between statically
   and `dynamically allocated types`.)

   **Inheritance:**

   This field is inherited by subtypes.

   **Default:**

   This slot has no default.  If this field is `NULL`,
   `Py_TPFLAGS_HAVE_GC` is used as the functional equivalent.

**`PyObject* PyTypeObject.tp_bases`**

   Tuple of base types.

   This field should be set to `NULL` and treated as read-only.
   Python will fill it in when the type is `initialized`.

   For the corresponding slot ID, see `Py_tp_bases`.

   **Warning:**

      Multiple inheritance does not work well for statically defined types.
      If you set `tp_bases` to a tuple, Python will not raise an error,
      but some slots will only be inherited from the first base.

   **Inheritance:**

   This field is not inherited.

**`PyObject* PyTypeObject.tp_mro`**

   Tuple containing the expanded set of base types, starting with the type itself
   and ending with `object`, in Method Resolution Order.

   This field should be set to `NULL` and treated as read-only.
   Python will fill it in when the type is `initialized`.

   **Inheritance:**

   This field is not inherited; it is calculated fresh by
   `PyType_Ready`.

**`PyObject* PyTypeObject.tp_cache`**

   Unused.  Internal use only.

   **Inheritance:**

   This field is not inherited.

**`void* PyTypeObject.tp_subclasses`**

   A collection of subclasses.  Internal use only.  May be an invalid pointer.

   To get a list of subclasses, call the Python method
   `type.__subclasses__`.

   Changed in version 3.12

      For some types, this field does not hold a valid `PyObject*`.
      The type was changed to `void*` to indicate this.

   **Inheritance:**

   This field is not inherited.

**`PyObject* PyTypeObject.tp_weaklist`**

   Weak reference list head, for weak references to this type object.  Not
   inherited.  Internal use only.

   Changed in version 3.12

      Internals detail: For the static builtin types this is always `NULL`,
      even if weakrefs are added.  Instead, the weakrefs for each are stored
      on `PyInterpreterState`.  Use the public C-API or the internal
      `_PyObject_GET_WEAKREFS_LISTPTR()` macro to avoid the distinction.

   **Inheritance:**

   This field is not inherited.

**`destructor PyTypeObject.tp_del`**

   This field is deprecated.  Use `PyTypeObject.tp_finalize` instead.

**`unsigned int PyTypeObject.tp_version_tag`**

   Used to index into the method cache.  Internal use only.

   **Inheritance:**

   This field is not inherited.

**`destructor PyTypeObject.tp_finalize`**

   An optional pointer to an instance finalization function.  This is the C
   implementation of the `object.__del__` special method.  Its signature
   is:

```python
void tp_finalize(PyObject *self);
```

   The primary purpose of finalization is to perform any non-trivial cleanup
   that must be performed before the object is destroyed, while the object and
   any other objects it directly or indirectly references are still in a
   consistent state.  The finalizer is allowed to execute
   arbitrary Python code.

   Before Python automatically finalizes an object, some of the object's direct
   or indirect referents might have themselves been automatically finalized.
   However, none of the referents will have been automatically cleared
   (`PyTypeObject.tp_clear`) yet.

   Other non-finalized objects might still be using a finalized object, so the
   finalizer must leave the object in a sane state (e.g., invariants are still
   met).

   **Note:**

      After Python automatically finalizes an object, Python might start
      automatically clearing (`PyTypeObject.tp_clear`) the object
      and its referents (direct and indirect).  Cleared objects are not
      guaranteed to be in a consistent state; a finalized object must be able
      to tolerate cleared referents.

   **Note:**

      An object is not guaranteed to be automatically finalized before its
      destructor (`PyTypeObject.tp_dealloc`) is called.  It is
      recommended to call `PyObject_CallFinalizerFromDealloc` at the
      beginning of `tp_dealloc` to guarantee that the object is
      always finalized before destruction.

   **Note:**

      The `PyTypeObject.tp_finalize` function can be called from any
      thread, although the `GIL` will be held.

   **Note:**

      The `tp_finalize` function can be called during shutdown,
      after some global variables have been deleted.  See the documentation of
      the `object.__del__` method for details.

   When Python finalizes an object, it behaves like the following algorithm:

   #. Python might mark the object as *finalized*.  Currently, Python always
      marks objects whose type supports garbage collection (i.e., the
      `Py_TPFLAGS_HAVE_GC` flag is set in
      `PyTypeObject.tp_flags`) and never marks other types of
      objects; this might change in a future version.
   #. If the object is not marked as *finalized* and its
      `tp_finalize` finalizer function is non-`NULL`, the
      finalizer function is called.
   #. If the finalizer function was called and the finalizer made the object
      reachable (i.e., there is a reference to the object and it is not a
      member of a `cyclic isolate`), then the finalizer is said to have
      *resurrected* the object.  It is unspecified whether the finalizer can
      also resurrect the object by adding a new reference to the object that
      does not make it reachable, i.e., the object is (still) a member of a
      cyclic isolate.
   #. If the finalizer resurrected the object, the object's pending destruction
      is canceled and the object's *finalized* mark might be removed if
      present.  Currently, Python never removes the *finalized* mark; this
      might change in a future version.

   *Automatic finalization* refers to any finalization performed by Python
   except via calls to `PyObject_CallFinalizer` or
   `PyObject_CallFinalizerFromDealloc`.  No guarantees are made about
   when, if, or how often an object is automatically finalized, except:

   * Python will not automatically finalize an object if it is reachable, i.e.,
     there is a reference to it and it is not a member of a `cyclic
     isolate`.
   * Python will not automatically finalize an object if finalizing it would
     not mark the object as *finalized*.  Currently, this applies to objects
     whose type does not support garbage collection, i.e., the
     `Py_TPFLAGS_HAVE_GC` flag is not set.  Such objects can still be
     manually finalized by calling `PyObject_CallFinalizer` or
     `PyObject_CallFinalizerFromDealloc`.
   * Python will not automatically finalize any two members of a `cyclic
     isolate` concurrently.
   * Python will not automatically finalize an object after it has
     automatically cleared (`PyTypeObject.tp_clear`) the object.
   * If an object is a member of a `cyclic isolate`, Python will not
     automatically finalize it after automatically clearing (see
     `PyTypeObject.tp_clear`) any other member.
   * Python will automatically finalize every member of a `cyclic
     isolate` before it automatically clears (see
     `PyTypeObject.tp_clear`) any of them.
   * If Python is going to automatically clear an object
     (`PyTypeObject.tp_clear`), it will automatically finalize the
     object first.

   Python currently only automatically finalizes objects that are members of a
   `cyclic isolate`, but future versions might finalize objects regularly
   before their destruction.

   To manually finalize an object, do not call this function directly; call
   `PyObject_CallFinalizer` or
   `PyObject_CallFinalizerFromDealloc` instead.

   `PyTypeObject.tp_finalize` should leave the current exception
   status unchanged.  The recommended way to write a non-trivial finalizer is
   to back up the exception at the beginning by calling
   `PyErr_GetRaisedException` and restore the exception at the end by
   calling `PyErr_SetRaisedException`.  If an exception is encountered
   in the middle of the finalizer, log and clear it with
   `PyErr_WriteUnraisable` or `PyErr_FormatUnraisable`.  For
   example:

```python
static void
foo_finalize(PyObject *self)
{
    // Save the current exception, if any.
    PyObject *exc = PyErr_GetRaisedException();

    // ...

    if (do_something_that_might_raise() != success_indicator) {
        PyErr_WriteUnraisable(self);
        goto done;
    }

done:
    // Restore the saved exception.  This silently discards any exception
    // raised above, so be sure to call PyErr_WriteUnraisable first if
    // necessary.
    PyErr_SetRaisedException(exc);
}
```

   **Inheritance:**

   This field is inherited by subtypes.

   New in version 3.4

   Changed in version 3.8

      Before version 3.8 it was necessary to set the
      `Py_TPFLAGS_HAVE_FINALIZE` flags bit in order for this field to be
      used.  This is no longer required.

   **See also:**

      * `442`: "Safe object finalization"
      * `life-cycle` for details about how this slot relates to other
        slots.
      * `PyObject_CallFinalizer`
      * `PyObject_CallFinalizerFromDealloc`

**`vectorcallfunc PyTypeObject.tp_vectorcall`**

   A `vectorcall function` to use for calls of this type
   object (rather than instances).
   In other words, `tp_vectorcall` can be used to optimize `type.__call__`,
   which typically returns a new instance of *type*.

   As with any vectorcall function, if `tp_vectorcall` is `NULL`,
   the *tp_call* protocol (`Py_TYPE(type)->tp_call`) is used instead.

   **Note:**

      The `vectorcall protocol` requires that the vectorcall
      function has the same behavior as the corresponding `tp_call`.
      This means that `type->tp_vectorcall` must match the behavior of
      `Py_TYPE(type)->tp_call`.

      Specifically, if *type* uses the default metaclass,
      `type->tp_vectorcall` must behave the same as
      `Py_TYPE(type)->tp_call`, which:

      - calls `type->tp_new`,

      - if the result is a subclass of *type*, calls `type->tp_init`
        on the result of `tp_new`, and

      - returns the result of `tp_new`.

      Typically, `tp_vectorcall` is overridden to optimize this process
      for specific `PyTypeObject.tp_new` and
      `PyTypeObject.tp_init`.
      When doing this for user-subclassable types, note that both can be
      overridden (using `object.__new__` and
      `object.__init__`, respectively).

   **Inheritance:**

   This field is never inherited.

   New in version 3.9 (the field exists since 3.8 but it's only used since 3.9)

**`unsigned char PyTypeObject.tp_watched`**

   Internal. Do not use.

   New in version 3.12

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
