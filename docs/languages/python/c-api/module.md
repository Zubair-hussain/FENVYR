# Module Objects

**`PyTypeObject PyModule_Type`**

   This instance of `PyTypeObject` represents the Python module type.  This
   is exposed to Python programs as `types.ModuleType`.

**`int PyModule_Check(PyObject *p)`**

   Return true if *p* is a module object, or a subtype of a module object.
   This function always succeeds.

**`int PyModule_CheckExact(PyObject *p)`**

   Return true if *p* is a module object, but not a subtype of
   `PyModule_Type`.  This function always succeeds.

**`PyObject* PyModule_NewObject(PyObject *name)`**

   Return a new module object with `module.__name__` set to *name*.
   The module's `__name__`, `module.__doc__`,
   `module.__package__` and `module.__loader__` attributes are
   filled in (all but `__name__` are set to `None`). The caller is
   responsible for setting a `module.__file__` attribute.

   Return `NULL` with an exception set on error.

   New in version 3.3

   Changed in version 3.4
      `module.__package__` and `module.__loader__` are now set to
      `None`.

**`PyObject* PyModule_New(const char *name)`**

   Similar to `PyModule_NewObject`, but the name is a UTF-8 encoded
   string instead of a Unicode object.

**`PyObject* PyModule_GetDict(PyObject *module)`**

   Return the dictionary object that implements *module*'s namespace; this object
   is the same as the `object.__dict__` attribute of the module object.
   If *module* is not a module object (or a subtype of a module object),
   `SystemError` is raised and `NULL` is returned.

   It is recommended extensions use other `PyModule_*` and
   `PyObject_*` functions rather than directly manipulate a module's
   `object.__dict__`.

   The returned reference is borrowed from the module; it is valid until
   the module is destroyed.

**`PyObject* PyModule_GetNameObject(PyObject *module)`**

   Return *module*'s `module.__name__` value.  If the module does not
   provide one, or if it is not a string, `SystemError` is raised and
   `NULL` is returned.

   New in version 3.3

**`const char* PyModule_GetName(PyObject *module)`**

   Similar to `PyModule_GetNameObject` but return the name encoded to
   `'utf-8'`.

   The returned buffer is only valid until the module is renamed or destroyed.
   Note that Python code may rename a module by setting its `module.__name__`
   attribute.

**`PyModuleDef* PyModule_GetDef(PyObject *module)`**

   Return a pointer to the `PyModuleDef` struct from which the module was
   created, or `NULL` if the module wasn't created from a definition.

   On error, return `NULL` with an exception set.
   Use `PyErr_Occurred` to tell this case apart from a missing
   `PyModuleDef`.

**`PyObject* PyModule_GetFilenameObject(PyObject *module)`**

   Return the name of the file from which *module* was loaded using *module*'s
   `module.__file__` attribute.  If this is not defined, or if it is not a
   string, raise `SystemError` and return `NULL`; otherwise return
   a reference to a Unicode object.

   New in version 3.2

**`const char* PyModule_GetFilename(PyObject *module)`**

   Similar to `PyModule_GetFilenameObject` but return the filename
   encoded to 'utf-8'.

   The returned buffer is only valid until the module's `module.__file__` attribute
   is reassigned or the module is destroyed.

   `PyModule_GetFilename` raises `UnicodeEncodeError` on
   unencodable filenames, use `PyModule_GetFilenameObject` instead.

---
Source: Python documentation, https://docs.python.org/3/c-api/module.html. Licence: PSF License 2, examples 0BSD.
