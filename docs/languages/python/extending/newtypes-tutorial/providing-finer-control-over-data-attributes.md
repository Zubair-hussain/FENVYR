# Defining Extension Types: Tutorial: Providing finer control over data attributes

In this section, we'll provide finer control over how the `first` and
`last` attributes are set in the `Custom` example. In the previous
version of our module, the instance variables `first` and `last`
could be set to non-string values or even deleted. We want to make sure that
these attributes always contain strings.

To provide greater control, over the `first` and `last` attributes,
we'll use custom getter and setter functions.  Here are the functions for
getting and setting the `first` attribute:

```python
static PyObject *
Custom_getfirst(PyObject *op, void *closure)
{
    CustomObject *self = (CustomObject *) op;
    Py_INCREF(self->first);
    return self->first;
}

static int
Custom_setfirst(PyObject *op, PyObject *value, void *closure)
{
    CustomObject *self = (CustomObject *) op;
    PyObject *tmp;
    if (value == NULL) {
        PyErr_SetString(PyExc_TypeError, "Cannot delete the first attribute");
        return -1;
    }
    if (!PyUnicode_Check(value)) {
        PyErr_SetString(PyExc_TypeError,
                        "The first attribute value must be a string");
        return -1;
    }
    tmp = self->first;
    Py_INCREF(value);
    self->first = value;
    Py_DECREF(tmp);
    return 0;
}
```

The getter function is passed a `Custom` object and a "closure", which is
a void pointer.  In this case, the closure is ignored.  (The closure supports an
advanced usage in which definition data is passed to the getter and setter. This
could, for example, be used to allow a single set of getter and setter functions
that decide the attribute to get or set based on data in the closure.)

The setter function is passed the `Custom` object, the new value, and the
closure.  The new value may be `NULL`, in which case the attribute is being
deleted.  In our setter, we raise an error if the attribute is deleted or if its
new value is not a string.

We create an array of `PyGetSetDef` structures:

```python
static PyGetSetDef Custom_getsetters[] = {
    {"first", Custom_getfirst, Custom_setfirst,
     "first name", NULL},
    {"last", Custom_getlast, Custom_setlast,
     "last name", NULL},
    {NULL}  /* Sentinel */
};
```

and register it in the `PyTypeObject.tp_getset` slot:

```python
.tp_getset = Custom_getsetters,
```

The last item in a `PyGetSetDef` structure is the "closure" mentioned
above.  In this case, we aren't using a closure, so we just pass `NULL`.

We also remove the member definitions for these attributes:

```python
static PyMemberDef Custom_members[] = {
    {"number", Py_T_INT, offsetof(CustomObject, number), 0,
     "custom number"},
    {NULL}  /* Sentinel */
};
```

We also need to update the `PyTypeObject.tp_init` handler to only
allow strings [#]_ to be passed:

```python
static int
Custom_init(PyObject *op, PyObject *args, PyObject *kwds)
{
    CustomObject *self = (CustomObject *) op;
    static char *kwlist[] = {"first", "last", "number", NULL};
    PyObject *first = NULL, *last = NULL, *tmp;

    if (!PyArg_ParseTupleAndKeywords(args, kwds, "|UUi", kwlist,
                                     &first, &last,
                                     &self->number))
        return -1;

    if (first) {
        tmp = self->first;
        Py_INCREF(first);
        self->first = first;
        Py_DECREF(tmp);
    }
    if (last) {
        tmp = self->last;
        Py_INCREF(last);
        self->last = last;
        Py_DECREF(tmp);
    }
    return 0;
}
```

With these changes, we can assure that the `first` and `last` members are
never `NULL` so we can remove checks for `NULL` values in almost all cases.
This means that most of the `Py_XDECREF` calls can be converted to
`Py_DECREF` calls.  The only place we can't change these calls is in
the `tp_dealloc` implementation, where there is the possibility that the
initialization of these members failed in `tp_new`.

We also rename the module initialization function and module name in the
initialization function, as we did before, and we add an extra definition to the
`setup.py` file.

---
Source: Python documentation, https://docs.python.org/3/extending/newtypes_tutorial.html. Licence: PSF License 2, examples 0BSD.
