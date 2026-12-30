# Type Object Structures: Async Object Structures

New in version 3.5

**`PyAsyncMethods`**

   This structure holds pointers to the functions required to implement
   `awaitable` and `asynchronous iterator` objects.

   Here is the structure definition:

```python
typedef struct {
    unaryfunc am_await;
    unaryfunc am_aiter;
    unaryfunc am_anext;
    sendfunc am_send;
} PyAsyncMethods;
```

**`unaryfunc PyAsyncMethods.am_await`**

   The signature of this function is:

```python
PyObject *am_await(PyObject *self);
```

   The returned object must be an `iterator`, i.e. `PyIter_Check`
   must return `1` for it.

   This slot may be set to `NULL` if an object is not an `awaitable`.

**`unaryfunc PyAsyncMethods.am_aiter`**

   The signature of this function is:

```python
PyObject *am_aiter(PyObject *self);
```

   Must return an `asynchronous iterator` object.
   See `object.__anext__` for details.

   This slot may be set to `NULL` if an object does not implement
   asynchronous iteration protocol.

**`unaryfunc PyAsyncMethods.am_anext`**

   The signature of this function is:

```python
PyObject *am_anext(PyObject *self);
```

   Must return an `awaitable` object.
   See `object.__anext__` for details.
   This slot may be set to `NULL`.

**`sendfunc PyAsyncMethods.am_send`**

   The signature of this function is:

```python
PySendResult am_send(PyObject *self, PyObject *arg, PyObject **result);
```

   See `PyIter_Send` for details.
   This slot may be set to `NULL`.

   New in version 3.10

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
