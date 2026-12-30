# Call Protocol: The *tp_call* Protocol

Instances of classes that set `PyTypeObject.tp_call` are callable.
The signature of the slot is:

```python
PyObject *tp_call(PyObject *callable, PyObject *args, PyObject *kwargs);
```

A call is made using a tuple for the positional arguments
and a dict for the keyword arguments, similarly to
`callable(*args, **kwargs)` in Python code.
*args* must be non-NULL (use an empty tuple if there are no arguments)
but *kwargs* may be *NULL* if there are no keyword arguments.

This convention is not only used by *tp_call*:
`PyTypeObject.tp_new` and `PyTypeObject.tp_init`
also pass arguments this way.

To call an object, use `PyObject_Call` or another
`call API`.

---
Source: Python documentation, https://docs.python.org/3/c-api/call.html. Licence: PSF License 2, examples 0BSD.
