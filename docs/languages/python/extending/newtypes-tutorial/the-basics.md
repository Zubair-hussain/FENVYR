# Defining Extension Types: Tutorial: The Basics

The `CPython` runtime sees all Python objects as variables of type
`PyObject*`, which serves as a "base type" for all Python objects.
The `PyObject` structure itself only contains the object's
`reference count` and a pointer to the object's "type object".
This is where the action is; the type object determines which (C) functions
get called by the interpreter when, for instance, an attribute gets looked up
on an object, a method called, or it is multiplied by another object.  These
C functions are called "type methods".

So, if you want to define a new extension type, you need to create a new type
object.

This sort of thing can only be explained by example, so here's a minimal, but
complete, module that defines a new type named `Custom` inside a C
extension module `custom`:

**Note:**
   What we're showing here is the traditional way of defining *static*
   extension types.  It should be adequate for most uses.  The C API also
   allows defining heap-allocated extension types using the
   `PyType_FromSpec` function, which isn't covered in this tutorial.

Now that's quite a bit to take in at once, but hopefully bits will seem familiar
from the previous chapter.  This file defines three things:

#. What a `Custom` **object** contains: this is the `CustomObject`
   struct, which is allocated once for each `Custom` instance.
#. How the `Custom` **type** behaves: this is the `CustomType` struct,
   which defines a set of flags and function pointers that the interpreter
   inspects when specific operations are requested.
#. How to define and execute the `custom` module: this is the
   `PyInit_custom` function and the associated `custom_module` struct for
   defining the module, and the `custom_module_exec` function to set up
   a fresh module object.

The first bit is:

```python
typedef struct {
    PyObject_HEAD
} CustomObject;
```

This is what a Custom object will contain.  `PyObject_HEAD` is mandatory
at the start of each object struct and defines a field called `ob_base`
of type `PyObject`, containing a pointer to a type object and a
reference count (these can be accessed using the macros `Py_TYPE`
and `Py_REFCNT` respectively).  The reason for the macro is to
abstract away the layout and to enable additional fields in `debug builds`.

**Note:**
   There is no semicolon above after the `PyObject_HEAD` macro.
   Be wary of adding one by accident: some compilers will complain.

Of course, objects generally store additional data besides the standard
`PyObject_HEAD` boilerplate; for example, here is the definition for
standard Python floats:

```python
typedef struct {
    PyObject_HEAD
    double ob_fval;
} PyFloatObject;
```

The second bit is the definition of the type object.

```python
static PyTypeObject CustomType = {
    .ob_base = PyVarObject_HEAD_INIT(NULL, 0)
    .tp_name = "custom.Custom",
    .tp_doc = PyDoc_STR("Custom objects"),
    .tp_basicsize = sizeof(CustomObject),
    .tp_itemsize = 0,
    .tp_flags = Py_TPFLAGS_DEFAULT,
    .tp_new = PyType_GenericNew,
};
```

**Note:**
   We recommend using C99-style designated initializers as above, to
   avoid listing all the `PyTypeObject` fields that you don't care
   about and also to avoid caring about the fields' declaration order.

The actual definition of `PyTypeObject` in `object.h` has
many more `fields` than the definition above.  The
remaining fields will be filled with zeros by the C compiler, and it's
common practice to not specify them explicitly unless you need them.

We're going to pick it apart, one field at a time:

```python
.ob_base = PyVarObject_HEAD_INIT(NULL, 0)
```

This line is mandatory boilerplate to initialize the `ob_base`
field mentioned above.

```python
.tp_name = "custom.Custom",
```

The name of our type.  This will appear in the default textual representation of
our objects and in some error messages, for example:

```python
>>> "" + custom.Custom()
Traceback (most recent call last):
  File "<stdin>", line 1, in <module>
TypeError: can only concatenate str (not "custom.Custom") to str
```

Note that the name is a dotted name that includes both the module name and the
name of the type within the module. The module in this case is `custom` and
the type is `Custom`, so we set the type name to `custom.Custom`.
Using the real dotted import path is important to make your type compatible
with the `pydoc` and `pickle` modules.

```python
.tp_basicsize = sizeof(CustomObject),
.tp_itemsize = 0,
```

This is so that Python knows how much memory to allocate when creating
new `Custom` instances.  `PyTypeObject.tp_itemsize` is
only used for variable-sized objects and should otherwise be zero.

**Note:**

   If you want your type to be subclassable from Python, and your type has the same
   `PyTypeObject.tp_basicsize` as its base type, you may have problems with multiple
   inheritance.  A Python subclass of your type will have to list your type first
   in its `type.__bases__`, or else it will not be able to call your type's
   `object.__new__` method without getting an error.  You can avoid this problem by
   ensuring that your type has a larger value for `PyTypeObject.tp_basicsize` than its
   base type does.  Most of the time, this will be true anyway, because either your
   base type will be `object`, or else you will be adding data members to
   your base type, and therefore increasing its size.

We set the class flags to `Py_TPFLAGS_DEFAULT`.

```python
.tp_flags = Py_TPFLAGS_DEFAULT,
```

All types should include this constant in their flags.  It enables all of the
members defined until at least Python 3.3.  If you need further members,
you will need to OR the corresponding flags.

We provide a doc string for the type in `PyTypeObject.tp_doc`.

```python
.tp_doc = PyDoc_STR("Custom objects"),
```

To enable object creation, we have to provide a `PyTypeObject.tp_new`
handler.  This is the equivalent of the Python method `object.__new__`, but
has to be specified explicitly.  In this case, we can just use the default
implementation provided by the API function `PyType_GenericNew`.

```python
.tp_new = PyType_GenericNew,
```

Everything else in the file should be familiar, except for some code in
`custom_module_exec`:

```python
if (PyType_Ready(&CustomType) < 0) {
    return -1;
}
```

This initializes the `Custom` type, filling in a number of members
to the appropriate default values, including `PyObject.ob_type` that we initially
set to `NULL`.

```python
if (PyModule_AddObjectRef(m, "Custom", (PyObject *) &CustomType) < 0) {
    return -1;
}
```

This adds the type to the module dictionary.  This allows us to create
`Custom` instances by calling the `Custom` class:

```python
>>> import custom
>>> mycustom = custom.Custom()
```

That's it!  All that remains is to build it; put the above code in a file called
`custom.c`,

in a file called `pyproject.toml`, and

```python
from setuptools import Extension, setup
setup(ext_modules=[Extension("custom", ["custom.c"])])
```

in a file called `setup.py`; then typing

```shell-session
$ python -m pip install .
```

in a shell should produce a file `custom.so` in a subdirectory
and install it; now fire up Python --- you should be able to `import custom`
and play around with `Custom` objects.

That wasn't so hard, was it?

Of course, the current Custom type is pretty uninteresting. It has no data and
doesn't do anything. It can't even be subclassed.

---
Source: Python documentation, https://docs.python.org/3/extending/newtypes_tutorial.html. Licence: PSF License 2, examples 0BSD.
