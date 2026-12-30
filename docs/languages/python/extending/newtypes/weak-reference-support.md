# Defining Extension Types: Assorted Topics: Weak Reference Support

One of the goals of Python's weak reference implementation is to allow any type
to participate in the weak reference mechanism without incurring the overhead on
performance-critical objects (such as numbers).

**See also:**
   Documentation for the `weakref` module.

For an object to be weakly referenceable, the extension type must set the
`Py_TPFLAGS_MANAGED_WEAKREF` bit of the `PyTypeObject.tp_flags`
field. The legacy `PyTypeObject.tp_weaklistoffset` field should
be left as zero.

If this flag is set, `Py_TPFLAGS_HAVE_GC` should also be set.

Concretely, here is how the statically declared type object would look:

```python
static PyTypeObject TrivialType = {
    PyVarObject_HEAD_INIT(NULL, 0)
    /* ... other members omitted for brevity ... */
    .tp_flags = Py_TPFLAGS_MANAGED_WEAKREF | ...,
};
```

The only further addition is that `tp_dealloc` needs to clear any weak
references (by calling `PyObject_ClearWeakRefs`):

```python
static void
Trivial_dealloc(PyObject *op)
{
    /* Clear weakrefs before clearing the object's state */
    PyObject_ClearWeakRefs(op);
    /* ... remainder of destruction code omitted for brevity ... */
    Py_TYPE(op)->tp_free(op);
}
```

If the type has a finalizer (`PyTypeObject.tp_finalize`),
clear weak references after calling `PyObject_CallFinalizerFromDealloc`,
because the finalizer can resurrect the object.

---
Source: Python documentation, https://docs.python.org/3/extending/newtypes.html. Licence: PSF License 2, examples 0BSD.
