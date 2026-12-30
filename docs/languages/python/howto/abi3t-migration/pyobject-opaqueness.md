# Migrating to Stable ABI for free threading (abi3t): PyObject opaqueness

The `PyObject` and `PyVarObject` structures are opaque
in `abi3t`.

Accessing their members is prohibited.
If you do this, switch to getter/setter functions mentioned in
their documentation:

- `PyObject.ob_type`
- `PyObject.ob_refcnt`
- `PyVarObject.ob_size`

Also, the *size* of the `PyObject` structures is
unknown to the compiler.
It can -- and *does* -- change between different CPython builds.

**Note:**

   While the size is available at runtime (for example as
   `sys.getsizeof(object())` in Python code), you should resist the
   temptation to calculate pointer offsets from it.
   The object memory layout is subject to change in future
   `abi3t` implementations.

### Custom type definitions

Since `PyObject` is opaque, the traditional way of defining
custom types no longer works:

```python
typedef struct {
   PyObject_HEAD  // expands to `PyObject ob_base;` which has unknown size

   int my_data;
} CustomObject;

static PyType_Spec CustomType_spec = {
   ...
   .basicsize = sizeof(CustomObject),
   ...
};
```

Most likely, all your class definitions, *and* all code that accesses
your classes' data, will need to be rewritten.
This will probably be the biggest change you need to support `abi3t`.

For each such type, instead of defining a `struct` for the entire instance,
define one with only the “additional” fields -- ones specific to your class,
not its superclasses:

```python
typedef struct {
   int my_data;
} CustomObjectData;
```

Change the name.
Almost all code that uses the struct will need to change
(notably, pointers to the new structure cannot be cast to/from `PyObject*`),
and changing the name will highlight the usages as compiler errors.
(If you use `typeof`, C++ `auto`, or similar ways to avoid
typing the type name, this won't work. Be extra careful, and consider running
tools to detect undefined behavior.)

Then, to create the class, use *negative* `basicsize` to indicate
“extra” storage space rather than *total* instance size:

```python
static PyType_Spec CustomType_spec = {
   ...
   .basicsize = -sizeof(CustomObjectData), /* note the minus sign */
   ...
};
```

If you use `Py_tp_members`, set the `Py_RELATIVE_OFFSET`
flag on each member and specify the `PyMemberDef.offset`
relative to your new struct.

### Custom type data access

Then comes the hard part: in all code that needs to access this struct,
you will need an additional `PyObject_GetTypeData` call to
retrieve a `CustomObjectData *` pointer from `PyObject *`:

```python
PyObject *obj = ...;
CustomObjectData *data = PyObject_GetTypeData(obj, cls);
```

Note that this call requires the *type object* for your class (`cls`).

If your class is not subclassable (that is, it does not use the
`Py_TPFLAGS_BASETYPE` flag), `cls` will be `Py_TYPE(obj)`.
Otherwise, **DO NOT USE** `Py_TYPE` with `PyObject_GetTypeData`:
it might return memory reserved to an unrelated subclass!
For example, if a user makes a subclass like this:

```python
class Sub(YourCustomClass):
   __slots__ = ('a', 'b')
```

then `Py_TYPE(obj)` is `Sub`, and the underlying memory may
look like this:

```text
╭─ PyObject *obj
│              ╭─ the pointer you want
│              │                    ╭─ PyObject_GetTypeData(obj, Py_TYPE(obj))
▼              ▼                    ▼
┌──────────┬───┬────────────────┬───┬─────────────┬───┬─────────────┐
│ PyObject │...│ CustomTypeData │...│ PyObject *a │...│ PyObject *b │
└──────────┴───┴────────────────┴───┴─────────────┴───┴─────────────┘
```

(Ellipses indicate possible padding.
Note that this memory layout is not guaranteed: future versions of Python may
add different padding or even switch the order of the structures.)

There are two main ways to get the right class:

- In instance methods, your implementation may use the `PyCMethod`
  signature (and the `METH_METHOD` bit in
  `PyMethodDef.ml_flags`),
  and get the class as the `defining_class` argument.
- Otherwise, give your class a unique static token using the
  `Py_tp_token` slot, and use:

```python
PyTypeObject *cls;
if (PyType_GetBaseByToken(Py_TYPE(obj), my_tp_token, &cls) < 0) {
    /* handle error */
}
CustomObjectData *data = PyObject_GetTypeData(obj, cls);
Py_DECREF(cls);
```

  Type tokens work similarly to module tokens covered `earlier in this
  guide`.

---
Source: Python documentation, https://docs.python.org/3/howto/abi3t-migration.html. Licence: PSF License 2, examples 0BSD.
