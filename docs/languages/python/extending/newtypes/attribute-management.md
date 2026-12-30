# Defining Extension Types: Assorted Topics: Attribute Management

For every object which can support attributes, the corresponding type must
provide the functions that control how the attributes are resolved.  There needs
to be a function which can retrieve attributes (if any are defined), and another
to set attributes (if setting attributes is allowed).  Removing an attribute is
a special case, for which the new value passed to the handler is `NULL`.

Python supports two pairs of attribute handlers; a type that supports attributes
only needs to implement the functions for one pair.  The difference is that one
pair takes the name of the attribute as a `char\*`, while the other
accepts a `PyObject*`.  Each type can use whichever pair makes more
sense for the implementation's convenience.

```python
getattrfunc  tp_getattr;        /* char * version */
setattrfunc  tp_setattr;
/* ... */
getattrofunc tp_getattro;       /* PyObject * version */
setattrofunc tp_setattro;
```

If accessing attributes of an object is always a simple operation (this will be
explained shortly), there are generic implementations which can be used to
provide the `PyObject*` version of the attribute management functions.
The actual need for type-specific attribute handlers almost completely
disappeared starting with Python 2.2, though there are many examples which have
not been updated to use some of the new generic mechanism that is available.

### Generic Attribute Management

Most extension types only use *simple* attributes.  So, what makes the
attributes simple?  There are only a couple of conditions that must be met:

#. The name of the attributes must be known when `PyType_Ready` is
   called.

#. No special processing is needed to record that an attribute was looked up or
   set, nor do actions need to be taken based on the value.

Note that this list does not place any restrictions on the values of the
attributes, when the values are computed, or how relevant data is stored.

When `PyType_Ready` is called, it uses three tables referenced by the
type object to create `descriptor`\s which are placed in the dictionary of the
type object.  Each descriptor controls access to one attribute of the instance
object.  Each of the tables is optional; if all three are `NULL`, instances of
the type will only have attributes that are inherited from their base type, and
should leave the `PyTypeObject.tp_getattro` and `PyTypeObject.tp_setattro` fields `NULL` as
well, allowing the base type to handle attributes.

The tables are declared as three fields of the type object:

```python
struct PyMethodDef *tp_methods;
struct PyMemberDef *tp_members;
struct PyGetSetDef *tp_getset;
```

If `PyTypeObject.tp_methods` is not `NULL`, it must refer to an array of
`PyMethodDef` structures.  Each entry in the table is an instance of this
structure:

```python
typedef struct PyMethodDef {
    const char  *ml_name;       /* method name */
    PyCFunction  ml_meth;       /* implementation function */
    int          ml_flags;      /* flags */
    const char  *ml_doc;        /* docstring */
} PyMethodDef;
```

One entry should be defined for each method provided by the type; no entries are
needed for methods inherited from a base type.  One additional entry is needed
at the end; it is a sentinel that marks the end of the array.  The
`PyMethodDef.ml_name` field of the sentinel must be `NULL`.

The second table is used to define attributes which map directly to data stored
in the instance.  A variety of primitive C types are supported, and access may
be read-only or read-write.  The structures in the table are defined as:

```python
typedef struct PyMemberDef {
    const char *name;
    int         type;
    Py_ssize_t  offset;
    int         flags;
    const char *doc;
} PyMemberDef;
```

For each entry in the table, a `descriptor` will be constructed and added to the
type which will be able to extract a value from the instance structure.  The
`PyMemberDef.type` field should contain a type code like `Py_T_INT` or
`Py_T_DOUBLE`; the value will be used to determine how to
convert Python values to and from C values.  The `PyMemberDef.flags` field is used to
store flags which control how the attribute can be accessed: you can set it to
`Py_READONLY` to prevent Python code from setting it.

An interesting advantage of using the `PyTypeObject.tp_members` table to build
descriptors that are used at runtime is that any attribute defined this way can
have an associated doc string simply by providing the text in the table.  An
application can use the introspection API to retrieve the descriptor from the
class object, and get the doc string using its `type.__doc__` attribute.

As with the `PyTypeObject.tp_methods` table, a sentinel entry with a
`PyMemberDef.name` value of `NULL` is required.

   Descriptor objects have two handler functions which correspond to the
   \member{tp_getattro} and \member{tp_setattro} handlers.  The
   \method{__get__()} handler is a function which is passed the descriptor,
   instance, and type objects, and returns the value of the attribute, or it
   returns \NULL{} and sets an exception.  The \method{__set__()} handler is
   passed the descriptor, instance, type, and new value;

### Type-specific Attribute Management

For simplicity, only the `char\*` version will be demonstrated here; the
type of the name parameter is the only difference between the `char\*`
and `PyObject*` flavors of the interface. This example effectively does
the same thing as the generic example above, but does not use the generic
support added in Python 2.2.  It explains how the handler functions are
called, so that if you do need to extend their functionality, you'll understand
what needs to be done.

The `PyTypeObject.tp_getattr` handler is called when the object requires an attribute
look-up.  It is called in the same situations where the `object.__getattr__`
method of a class would be called.

Here is an example:

```python
static PyObject *
newdatatype_getattr(PyObject *op, char *name)
{
    newdatatypeobject *self = (newdatatypeobject *) op;
    if (strcmp(name, "data") == 0) {
        return PyLong_FromLong(self->data);
    }

    PyErr_Format(PyExc_AttributeError,
                 "'%.100s' object has no attribute '%.400s'",
                 Py_TYPE(self)->tp_name, name);
    return NULL;
}
```

The `PyTypeObject.tp_setattr` handler is called when the `object.__setattr__` or
`object.__delattr__` method of a class instance would be called.  When an
attribute should be deleted, the third parameter will be `NULL`.  Here is an
example that simply raises an exception; if this were really all you wanted, the
`PyTypeObject.tp_setattr` handler should be set to `NULL`.

```python
static int
newdatatype_setattr(PyObject *op, char *name, PyObject *v)
{
    PyErr_Format(PyExc_RuntimeError, "Read-only attribute: %s", name);
    return -1;
}
```

---
Source: Python documentation, https://docs.python.org/3/extending/newtypes.html. Licence: PSF License 2, examples 0BSD.
