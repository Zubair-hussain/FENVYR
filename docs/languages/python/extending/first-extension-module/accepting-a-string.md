# Your first C API extension module: Accepting a string

Finally, let's handle the function argument.

Our C function, `spam_system`, takes two arguments.
The first one, `PyObject *self`, will be set to the `spam` module
object.
This isn't useful in our case, so we'll ignore it.

The other one, `PyObject *arg`, will be set to the object that the user
passed from Python.
We expect that it should be a Python string.
In order to use the information in it, we will need
to convert it to a C value -- in this case, a C string (`const char *`).

There's a slight type mismatch here: Python's `str` objects store
Unicode text, but C strings are arrays of bytes.
So, we'll need to *encode* the data, and we'll use the UTF-8 encoding for it.
(UTF-8 might not always be correct for system commands, but it's what
`str.encode` uses by default,
and the C API has special support for it.)

The function to encode a Python string into a UTF-8 buffer is named
`PyUnicode_AsUTF8AndSize` [#why-pyunicodeasutf8]_.
Call it like this:

```c
static PyObject *
spam_system(PyObject *self, PyObject *arg)
{
   const char *command = PyUnicode_AsUTF8AndSize(arg, NULL);
   int status = 3;
   PyObject *result = PyLong_FromLong(status);
   return result;
}
```

If `PyUnicode_AsUTF8AndSize` is successful, *command* will point to the
resulting C string -- a zero-terminated array of bytes [#embedded-nul]_.
This buffer is managed by the *arg* object, which means we don't need to free
it, but we must follow some rules:

* We should only use the buffer inside the `spam_system` function.
  After `spam_system` returns, *arg* and the buffer it manages might be
  garbage-collected.
* We must not modify it. This is why we use `const`.

If `PyUnicode_AsUTF8AndSize` was *not* successful, it returns a `NULL`
pointer.
When calling *any* Python C API, we always need to handle such error cases.
The way to do this in general is left for later chapters of this documentation.
For now, be assured that we are already handling errors from
`PyLong_FromLong` correctly.

For the `PyUnicode_AsUTF8AndSize` call, the correct way to handle
errors is returning `NULL` from `spam_system`.
Add an `if` block for this:

```c
static PyObject *
spam_system(PyObject *self, PyObject *arg)
{
   const char *command = PyUnicode_AsUTF8AndSize(arg, NULL);
   if (command == NULL) {
      return NULL;
   }
   int status = 3;
   PyObject *result = PyLong_FromLong(status);
   return result;
}
```

To test that error handling works, compile again, restart Python so that
`import spam` picks up the new version of your module, and try passing
a non-string value to your function:

```python
>>> import spam
>>> spam.system(3)
Traceback (most recent call last):
   ...
TypeError: bad argument type for built-in operation
```

Now, all that is left is calling the C library function `system` with
the `char *` buffer, and using its result instead of the `3`:

```c
static PyObject *
spam_system(PyObject *self, PyObject *arg)
{
   const char *command = PyUnicode_AsUTF8AndSize(arg, NULL);
   if (command == NULL) {
      return NULL;
   }
   int status = system(command);
   PyObject *result = PyLong_FromLong(status);
   return result;
}
```

Compile your module, restart Python, and test.
This time, you should see your username -- the output of the `whoami`
system command:

```python
>>> import spam
>>> result = spam.system('whoami')
User Name
>>> result
0
```

You can also test with other commands, like `ls`, `dir`, or one
that doesn't exist:

```python
>>> import spam
>>> result = spam.system('nonexistent-command')
sh: line 1: nonexistent-command: command not found
>>> result
32512
```

---
Source: Python documentation, https://docs.python.org/3/extending/first-extension-module.html. Licence: PSF License 2, examples 0BSD.
