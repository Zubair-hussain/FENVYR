# Defining Extension Types: Assorted Topics: Object Presentation

In Python, there are two ways to generate a textual representation of an object:
the `repr` function, and the `str` function.  (The `print`
function just calls `str`.)  These handlers are both optional.

```python
reprfunc tp_repr;
reprfunc tp_str;
```

The `PyTypeObject.tp_repr` handler should return a string object containing a
representation of the instance for which it is called.  Here is a simple
example:

```python
static PyObject *
newdatatype_repr(PyObject *op)
{
    newdatatypeobject *self = (newdatatypeobject *) op;
    return PyUnicode_FromFormat("Repr-ified_newdatatype{{size:%d}}",
                                self->obj_UnderlyingDatatypePtr->size);
}
```

If no `PyTypeObject.tp_repr` handler is specified, the interpreter will supply a
representation that uses the type's `PyTypeObject.tp_name` and a uniquely identifying
value for the object.

The `PyTypeObject.tp_str` handler is to `str` what the `PyTypeObject.tp_repr` handler
described above is to `repr`; that is, it is called when Python code calls
`str` on an instance of your object.  Its implementation is very similar
to the `PyTypeObject.tp_repr` function, but the resulting string is intended for human
consumption.  If `PyTypeObject.tp_str` is not specified, the `PyTypeObject.tp_repr` handler is
used instead.

Here is a simple example:

```python
static PyObject *
newdatatype_str(PyObject *op)
{
    newdatatypeobject *self = (newdatatypeobject *) op;
    return PyUnicode_FromFormat("Stringified_newdatatype{{size:%d}}",
                                self->obj_UnderlyingDatatypePtr->size);
}
```

---
Source: Python documentation, https://docs.python.org/3/extending/newtypes.html. Licence: PSF License 2, examples 0BSD.
