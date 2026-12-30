# Defining Extension Types: Tutorial: Supporting cyclic garbage collection

Python has a `cyclic garbage collector (GC)` that
can identify unneeded objects even when their reference counts are not zero.
This can happen when objects are involved in cycles.  For example, consider:

```python
>>> l = []
>>> l.append(l)
>>> del l
```

In this example, we create a list that contains itself. When we delete it, it
still has a reference from itself. Its reference count doesn't drop to zero.
Fortunately, Python's cyclic garbage collector will eventually figure out that
the list is garbage and free it.

In the second version of the `Custom` example, we allowed any kind of
object to be stored in the `first` or `last` attributes [#]_.
Besides, in the second and third versions, we allowed subclassing
`Custom`, and subclasses may add arbitrary attributes.  For any of
those two reasons, `Custom` objects can participate in cycles:

```python
>>> import custom3
>>> class Derived(custom3.Custom): pass
...
>>> n = Derived()
>>> n.some_attribute = n
```

To allow a `Custom` instance participating in a reference cycle to
be properly detected and collected by the cyclic GC, our `Custom` type
needs to fill two additional slots and to enable a flag that enables these slots:

First, the traversal method lets the cyclic GC know about subobjects that could
participate in cycles:

```python
static int
Custom_traverse(PyObject *op, visitproc visit, void *arg)
{
    CustomObject *self = (CustomObject *) op;
    int vret;
    if (self->first) {
        vret = visit(self->first, arg);
        if (vret != 0)
            return vret;
    }
    if (self->last) {
        vret = visit(self->last, arg);
        if (vret != 0)
            return vret;
    }
    return 0;
}
```

For each subobject that can participate in cycles, we need to call the
`visit` function, which is passed to the traversal method. The
`visit` function takes as arguments the subobject and the extra argument
*arg* passed to the traversal method.  It returns an integer value that must be
returned if it is non-zero.

Python provides a `Py_VISIT` macro that automates calling visit
functions.  With `Py_VISIT`, we can minimize the amount of boilerplate
in `Custom_traverse`:

```python
static int
Custom_traverse(PyObject *op, visitproc visit, void *arg)
{
    CustomObject *self = (CustomObject *) op;
    Py_VISIT(self->first);
    Py_VISIT(self->last);
    return 0;
}
```

**Note:**
   The `PyTypeObject.tp_traverse` implementation must name its
   arguments exactly *visit* and *arg* in order to use `Py_VISIT`.

Second, we need to provide a method for clearing any subobjects that can
participate in cycles:

```python
static int
Custom_clear(PyObject *op)
{
    CustomObject *self = (CustomObject *) op;
    Py_CLEAR(self->first);
    Py_CLEAR(self->last);
    return 0;
}
```

Notice the use of the `Py_CLEAR` macro.  It is the recommended and safe
way to clear data attributes of arbitrary types while decrementing
their reference counts.  If you were to call `Py_XDECREF` instead
on the attribute before setting it to `NULL`, there is a possibility
that the attribute's destructor would call back into code that reads the
attribute again (*especially* if there is a reference cycle).

**Note:**
   You could emulate `Py_CLEAR` by writing:

```python
PyObject *tmp;
tmp = self->first;
self->first = NULL;
Py_XDECREF(tmp);
```

   Nevertheless, it is much easier and less error-prone to always
   use `Py_CLEAR` when deleting an attribute.  Don't
   try to micro-optimize at the expense of robustness!

The deallocator `Custom_dealloc` may call arbitrary code when clearing
attributes.  It means the circular GC can be triggered inside the function.
Since the GC assumes reference count is not zero, we need to untrack the object
from the GC by calling `PyObject_GC_UnTrack` before clearing members.
Here is our reimplemented deallocator using `PyObject_GC_UnTrack`
and `Custom_clear`:

```python
static void
Custom_dealloc(PyObject *op)
{
    PyObject_GC_UnTrack(op);
    (void)Custom_clear(op);
    Py_TYPE(op)->tp_free(op);
}
```

Finally, we add the `Py_TPFLAGS_HAVE_GC` flag to the class flags:

```python
.tp_flags = Py_TPFLAGS_DEFAULT | Py_TPFLAGS_BASETYPE | Py_TPFLAGS_HAVE_GC,
```

That's pretty much it.  If we had written custom `PyTypeObject.tp_alloc` or
`PyTypeObject.tp_free` handlers, we'd need to modify them for cyclic
garbage collection.  Most extensions will use the versions automatically provided.

---
Source: Python documentation, https://docs.python.org/3/extending/newtypes_tutorial.html. Licence: PSF License 2, examples 0BSD.
