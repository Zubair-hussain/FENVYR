# Type Object Structures: PyObject Slots

The type object structure extends the `PyVarObject` structure. The
`PyVarObject.ob_size` field is used for dynamic types (created by `type_new`,
usually called from a class statement). Note that `PyType_Type` (the
metatype) initializes `PyTypeObject.tp_itemsize`, which means that its instances (i.e.
type objects) *must* have the `PyVarObject.ob_size` field.

`PyObject.ob_refcnt`

   The type object's reference count is initialized to `1` by the
   `PyObject_HEAD_INIT` macro.  Note that for `statically allocated type
   objects`, the type's instances (objects whose `PyObject.ob_type`
   points back to the type) do *not* count as references.  But for
   `dynamically allocated type objects`, the instances *do*
   count as references.

   **Inheritance:**

   This field is not inherited by subtypes.

`PyObject.ob_type`

   This is the type's type, in other words its metatype.  It is initialized by the
   argument to the `PyObject_HEAD_INIT` macro, and its value should normally be
   `&PyType_Type`.  However, for dynamically loadable extension modules that must
   be usable on Windows (at least), the compiler complains that this is not a valid
   initializer.  Therefore, the convention is to pass `NULL` to the
   `PyObject_HEAD_INIT` macro and to initialize this field explicitly at the
   start of the module's initialization function, before doing anything else.  This
   is typically done like this:

```python
Foo_Type.ob_type = &PyType_Type;
```

   This should be done before any instances of the type are created.
   `PyType_Ready` checks if `PyObject.ob_type` is `NULL`, and if so,
   initializes it to the `PyObject.ob_type` field of the base class.
   `PyType_Ready` will not change this field if it is non-zero.

   **Inheritance:**

   This field is inherited by subtypes.

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
