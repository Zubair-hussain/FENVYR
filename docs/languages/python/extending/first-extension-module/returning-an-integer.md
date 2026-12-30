# Your first C API extension module: Returning an integer

Now, let's take a look at the return value.
Instead of `None`, we'll want `spam.system` to return a number -- that is,
a Python `int` object.
Eventually this will be the exit code of a system command,
but let's start with a fixed value, say, `3`.

The Python C API provides a function to create a Python `int` object
from a C `int` value: `PyLong_FromLong`. [#why-pylongfromlong]_

To call it, replace the `Py_RETURN_NONE` with the following 3 lines:

```c
static PyObject *
spam_system(PyObject *self, PyObject *arg)
{
   int status = 3;
   PyObject *result = PyLong_FromLong(status);
   return result;
}
```

Recompile, restart the Python interpreter again,
and check that the function now returns 3:

```python
>>> import spam
>>> spam.system('whoami')
3
```

---
Source: Python documentation, https://docs.python.org/3/extending/first-extension-module.html. Licence: PSF License 2, examples 0BSD.
