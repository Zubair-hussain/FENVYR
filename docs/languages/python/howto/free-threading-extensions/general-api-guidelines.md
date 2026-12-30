# C API extension support for free threading: General API Guidelines

Most of the C API is thread-safe, but there are some exceptions.

* **Struct Fields**: Accessing fields in Python C API objects or structs
  directly is not thread-safe if the field may be concurrently modified.
* **Macros**: Accessor macros like `PyList_GET_ITEM`,
  `PyList_SET_ITEM`, and macros like
  `PySequence_Fast_GET_SIZE` that use the object returned by
  `PySequence_Fast` do not perform any error checking or locking.
  These macros are not thread-safe if the container object may be modified
  concurrently.
* **Borrowed References**: C API functions that return
  `borrowed references` may not be thread-safe if
  the containing object is modified concurrently.  See the section on
  `borrowed references` for more information.

### Container Thread Safety

Containers like `PyListObject`,
`PyDictObject`, and `PySetObject` perform internal locking
in the free-threaded build.  For example, the `PyList_Append` will
lock the list before appending an item.

#### `PyDict_Next`

A notable exception is `PyDict_Next`, which does not lock the
dictionary.  You should use `Py_BEGIN_CRITICAL_SECTION` to protect
the dictionary while iterating over it if the dictionary may be concurrently
modified:

```python
Py_BEGIN_CRITICAL_SECTION(dict);
PyObject *key, *value;
Py_ssize_t pos = 0;
while (PyDict_Next(dict, &pos, &key, &value)) {
    ...
}
Py_END_CRITICAL_SECTION();
```

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-extensions.html. Licence: PSF License 2, examples 0BSD.
