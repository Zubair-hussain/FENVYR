# Defining extension modules: Multiple module instances

By default, extension modules are not singletons.
For example, if the `sys.modules` entry is removed and the module
is re-imported, a new module object is created and, typically, populated with
fresh method and type objects.
The old module is subject to normal garbage collection.
This mirrors the behavior of pure-Python modules.

Additional module instances may be created in
`sub-interpreters`
or after Python runtime reinitialization
(`Py_Finalize` and `Py_Initialize`).
In these cases, sharing Python objects between module instances would likely
cause crashes or undefined behavior.

To avoid such issues, each instance of an extension module should
be *isolated*: changes to one instance should not implicitly affect the others,
and all state owned by the module, including references to Python objects,
should be specific to a particular module instance.
See `isolating-extensions-howto` for more details and a practical guide.

A simpler way to avoid these issues is
`raising an error on repeated initialization`.

All modules are expected to support
`sub-interpreters`, or otherwise explicitly
signal a lack of support.
This is usually achieved by isolation or blocking repeated initialization,
as above.
A module may also be limited to the main interpreter using
the `Py_mod_multiple_interpreters` slot.

---
Source: Python documentation, https://docs.python.org/3/c-api/extension-modules.html. Licence: PSF License 2, examples 0BSD.
