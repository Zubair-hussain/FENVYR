# Defining Extension Types: Tutorial: Subclassing other types

It is possible to create new extension types that are derived from existing
types. It is easiest to inherit from the built in types, since an extension can
easily use the `PyTypeObject` it needs. It can be difficult to share
these `PyTypeObject` structures between extension modules.

In this example we will create a `SubList` type that inherits from the
built-in `list` type. The new type will be completely compatible with
regular lists, but will have an additional `increment` method that
increases an internal counter:

```python
>>> import sublist
>>> s = sublist.SubList(range(3))
>>> s.extend(s)
>>> print(len(s))
6
>>> print(s.increment())
1
>>> print(s.increment())
2
```

As you can see, the source code closely resembles the `Custom` examples in
previous sections. We will break down the main differences between them.

```python
typedef struct {
    PyListObject list;
    int state;
} SubListObject;
```

The primary difference for derived type objects is that the base type's
object structure must be the first value.  The base type will already include
the `PyObject_HEAD` at the beginning of its structure.

When a Python object is a `SubList` instance, its `PyObject *` pointer
can be safely cast to both `PyListObject *` and `SubListObject *`:

```python
static int
SubList_init(PyObject *op, PyObject *args, PyObject *kwds)
{
    SubListObject *self = (SubListObject *) op;
    if (PyList_Type.tp_init(op, args, kwds) < 0)
        return -1;
    self->state = 0;
    return 0;
}
```

We see above how to call through to the `object.__init__` method of the base
type.

This pattern is important when writing a type with custom
`PyTypeObject.tp_new` and `PyTypeObject.tp_dealloc`
members.  The `PyTypeObject.tp_new` handler should not actually
create the memory for the object with its `PyTypeObject.tp_alloc`,
but let the base class handle it by calling its own `PyTypeObject.tp_new`.

The `PyTypeObject` struct supports a `PyTypeObject.tp_base`
specifying the type's concrete base class.  Due to cross-platform compiler
issues, you can't fill that field directly with a reference to
`PyList_Type`; it should be done in the `Py_mod_exec`
function:

```python
static int
sublist_module_exec(PyObject *m)
{
    SubListType.tp_base = &PyList_Type;
    if (PyType_Ready(&SubListType) < 0) {
        return -1;
    }

    if (PyModule_AddObjectRef(m, "SubList", (PyObject *) &SubListType) < 0) {
        return -1;
    }

    return 0;
}
```

Before calling `PyType_Ready`, the type structure must have the
`PyTypeObject.tp_base` slot filled in.  When we are deriving an
existing type, it is not necessary to fill out the `PyTypeObject.tp_alloc`
slot with `PyType_GenericAlloc` -- the allocation function from the base
type will be inherited.

After that, calling `PyType_Ready` and adding the type object to the
module is the same as with the basic `Custom` examples.

---
Source: Python documentation, https://docs.python.org/3/extending/newtypes_tutorial.html. Licence: PSF License 2, examples 0BSD.
