# Defining extension modules: PyInit function

This functionality will not get new features,
   but there are no plans to remove it.

Instead of `PyModExport_modulename`, an extension module can define
an older-style `initialization function` with the signature:

**`PyObject* PyInit_modulename(void)`**

Its name should be `PyInit_{<name>}`, with `<name>` replaced by the
name of the module.
For non-ASCII module names, use `PyInitU_{<name>}` instead, with
`<name>` encoded in the same way as for the
`export hook` (that is, using Punycode
with underscores).

If a module exports both `PyInit_{<name>}` and
`PyModExport_{<name>}`, the `PyInit_{<name>}` function
is ignored.

Like with `PyMODEXPORT_FUNC`, it is recommended to define the
initialization function using a helper macro:

**`PyMODINIT_FUNC`**

   Declare an extension module initialization function.
   This macro:

   * specifies the `PyObject*` return type,
   * adds any special linkage declarations required by the platform, and
   * for C++, declares the function as `extern "C"`.

Normally, the initialization function (`PyInit_modulename`) returns
a `PyModuleDef` instance with non-`NULL`
`PyModuleDef.m_slots`. This allows Python to use
`multi-phase initialization`.

Before it is returned, the `PyModuleDef` instance must be initialized
using the following function:

**`PyObject* PyModuleDef_Init(PyModuleDef *def)`**

   Ensure a module definition is a properly initialized Python object that
   correctly reports its type and a reference count.

   Return *def* cast to `PyObject*`, or `NULL` if an error occurred.

   Calling this function is required before returning a `PyModuleDef`
   from a module initialization function.
   It should not be used in other contexts.

   Note that Python assumes that `PyModuleDef` structures are statically
   allocated.
   This function may return either a new reference or a borrowed one;
   this reference must not be released.

   New in version 3.5

For example, a module called `spam` would be defined like this:

```python
static struct PyModuleDef spam_module = {
    .m_base = PyModuleDef_HEAD_INIT,
    .m_name = "spam",
    ...
};

PyMODINIT_FUNC
PyInit_spam(void)
{
    return PyModuleDef_Init(&spam_module);
}
```

### Legacy single-phase initialization

   Single-phase initialization is a legacy mechanism to initialize extension
   modules, with known drawbacks and design flaws. Extension module authors
   are encouraged to use multi-phase initialization instead.

   However, there are no plans to remove support for it.

In single-phase initialization, the old-style
`initialization function` (`PyInit_modulename`)
should create, populate and return a module object.
This is typically done using `PyModule_Create` and functions like
`PyModule_AddObjectRef`.

Single-phase initialization differs from the `default`
in the following ways:

* Single-phase modules with `PyModuleDef.m_size` set to -1 are,
  or rather *contain*, “singletons”.

  When such a module is first initialized, Python saves the contents of
  the module's `__dict__` (that is, typically, the module's functions and
  types).

  For subsequent imports, Python does not call the initialization function
  again.
  Instead, it creates a new module object with a new `__dict__`, and copies
  the saved contents to it.
  Modules are matched to the saved contents by a (*module_name*, *file_name*)
  tuple where:

  - *module_name* is the module's full dotted name, taken from
    `ModuleSpec.name`
    (or the equivalent argument of the importing function).
    Note that names that the initialization function uses to create the module
    (for example, `PyModuleDef.m_name`) are not taken into account.
  - *file_name* is the extension's file name.
    It is unset for modules not loaded from a file, such as built-ins and
    modules added with `PyImport_CreateModuleFromInitfunc` or
    `PyImport_AppendInittab`.

  As part of the first initialization, Python also adds the module to
  `sys.modules` under its name.
  For example, given a single-phase module `_testsinglephase`
  [#testsinglephase]_ that defines a function `sum` and an exception class
  `error`:

```python
>>> import sys
>>> import _testsinglephase as one
>>> del sys.modules['_testsinglephase']
>>> import _testsinglephase as two
>>> one is two
False
>>> one.__dict__ is two.__dict__
False
>>> one.sum is two.sum
True
>>> one.error is two.error
True
```

  The exact behavior should be considered a CPython implementation detail.

* For single-phase modules with non-negative `PyModuleDef.m_size`,
  Python may cache a pointer to the initialization function under the
  (*module_name*, *file_name*) key as for `m_size == -1`.

  Subsequent imports that specify a different initialization function
  (for example, using `PyImport_CreateModuleFromInitfunc`)
  may call either the cached function or the provided "new" one.

  The exact behavior should again be considered a CPython implementation detail.

* To work around the fact that `PyInit_modulename` does not take a *spec*
  argument, some state of the import machinery is saved and applied to the
  first suitable module created during the `PyInit_modulename` call.
  Specifically, when a sub-module is imported, this mechanism prepends the
  parent package name to the name of the module.

  A single-phase `PyInit_modulename` function should create “its” module
  object as soon as possible, before any other module objects can be created.

* Non-ASCII module names (`PyInitU_modulename`) are not supported.

* Single-phase modules support module lookup functions like
  `PyState_FindModule`.

* The module's `PyModuleDef.m_slots` must be NULL.

---
Source: Python documentation, https://docs.python.org/3/c-api/extension-modules.html. Licence: PSF License 2, examples 0BSD.
