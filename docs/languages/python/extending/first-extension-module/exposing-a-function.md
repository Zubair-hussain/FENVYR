# Your first C API extension module: Exposing a function

To expose the `system` C function directly to Python,
we'll need to write a layer of glue code to convert arguments from Python
objects to C values, and the C return value back to Python.

One of the simplest ways to write glue code is a "`METH_O`" function,
which takes two Python objects and returns one.
All Python objects -- regardless of the Python type -- are represented in C
as pointers to the `PyObject` structure.

Add such a function above the slots array:

```python
static PyObject *
spam_system(PyObject *self, PyObject *arg)
{
   Py_RETURN_NONE;
}
```

For now, we ignore the arguments, and use the `Py_RETURN_NONE`
macro, which expands to a `return` statement that properly returns
a Python `None` object.

Recompile your extension to make sure you don't have syntax errors.
We haven't yet added `spam_system` to the module, so you might get a
warning that `spam_system` is unused.

### Method definitions

To expose the C function to Python, you will need to provide several pieces of
information in a structure called
`PyMethodDef` [#why-pymethoddef]_:

* `ml_name`: the name of the Python function;
* `ml_doc`: a docstring;
* `ml_meth`: the C function to be called; and
* `ml_flags`: a set of flags describing details like how Python arguments are
  passed to the C function.
  We'll use `METH_O` here -- the flag that matches our
  `spam_system` function's signature.

Because modules typically create several functions, these definitions
need to be collected in an array, with a zero-filled sentinel at the end.
Add this array just below the `spam_system` function:

As with module slots, a zero-filled sentinel marks the end of the array.

Next, we'll add the method to the module.
Add a `Py_mod_methods` slot to your `PySlot` array:

Recompile your extension again, and test it.
Be sure to restart the Python interpreter, so that `import spam` picks
up the new version of the module.

You should now be able to call the function:

```python
>>> import spam
>>> print(spam.system)
<built-in function system>
>>> print(spam.system('whoami'))
None
```

Note that our `spam.system` does not yet run the `whoami` command;
it only returns `None`.

Check that the function accepts exactly one argument, as specified by
the `METH_O` flag:

```python
>>> print(spam.system('too', 'many', 'arguments'))
Traceback (most recent call last):
   ...
TypeError: spam.system() takes exactly one argument (3 given)
```

---
Source: Python documentation, https://docs.python.org/3/extending/first-extension-module.html. Licence: PSF License 2, examples 0BSD.
