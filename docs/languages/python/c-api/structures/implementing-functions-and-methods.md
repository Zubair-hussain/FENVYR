# Common Object Structures: Implementing functions and methods

**`PyCFunction`**

   Type of the functions used to implement most Python callables in C.
   Functions of this type take two `PyObject*` parameters and return
   one such value.  If the return value is `NULL`, an exception shall have
   been set.  If not `NULL`, the return value is interpreted as the return
   value of the function as exposed in Python.  The function must return a new
   reference.

   The function signature is:

```python
PyObject *PyCFunction(PyObject *self,
                      PyObject *args);
```

**`PyCFunctionWithKeywords`**

   Type of the functions used to implement Python callables in C
   with signature `METH_VARARGS | METH_KEYWORDS`.
   The function signature is:

```python
PyObject *PyCFunctionWithKeywords(PyObject *self,
                                  PyObject *args,
                                  PyObject *kwargs);
```

**`PyCFunctionFast`**

   Type of the functions used to implement Python callables in C
   with signature `METH_FASTCALL`.
   The function signature is:

```python
PyObject *PyCFunctionFast(PyObject *self,
                          PyObject *const *args,
                          Py_ssize_t nargs);
```

**`PyCFunctionFastWithKeywords`**

   Type of the functions used to implement Python callables in C
   with signature `METH_FASTCALL | METH_KEYWORDS`.
   The function signature is:

```python
PyObject *PyCFunctionFastWithKeywords(PyObject *self,
                                      PyObject *const *args,
                                      Py_ssize_t nargs,
                                      PyObject *kwnames);
```

**`PyCMethod`**

   Type of the functions used to implement Python callables in C
   with signature `METH_METHOD | METH_FASTCALL | METH_KEYWORDS`.
   The function signature is:

```python
PyObject *PyCMethod(PyObject *self,
                    PyTypeObject *defining_class,
                    PyObject *const *args,
                    Py_ssize_t nargs,
                    PyObject *kwnames)
```

   New in version 3.9

**`PyMethodDef`**

   Structure used to describe a method of an extension type.  This structure has
   four fields:

   **`const char *ml_name`**

      Name of the method.

      A `NULL` *ml_name* marks the end of a `PyMethodDef` array.

   **`PyCFunction ml_meth`**

      Pointer to the C implementation.

   **`int ml_flags`**

      Flags bits indicating how the call should be constructed.

   **`const char *ml_doc`**

      Points to the contents of the docstring.

The `PyMethodDef.ml_meth` is a C function pointer.
The functions may be of different
types, but they always return `PyObject*`.  If the function is not of
the `PyCFunction`, the compiler will require a cast in the method table.
Even though `PyCFunction` defines the first parameter as
`PyObject*`, it is common that the method implementation uses the
specific C type of the *self* object.

The `PyMethodDef.ml_flags` field is a bitfield which can include
the following flags.
The individual flags indicate either a calling convention or a binding
convention.

There are these calling conventions:

**`METH_VARARGS`**

   This is the typical calling convention, where the methods have the type
   `PyCFunction`. The function expects two `PyObject*` values.
   The first one is the *self* object for methods; for module functions, it is
   the module object.  The second parameter (often called *args*) is a tuple
   object representing all arguments. This parameter is typically processed
   using `PyArg_ParseTuple` or `PyArg_UnpackTuple`.

**`METH_KEYWORDS`**

   Can only be used in certain combinations with other flags:
   `METH_VARARGS | METH_KEYWORDS`,
   `METH_FASTCALL | METH_KEYWORDS` and
   `METH_METHOD | METH_FASTCALL | METH_KEYWORDS`.

`METH_VARARGS | METH_KEYWORDS`
   Methods with these flags must be of type `PyCFunctionWithKeywords`.
   The function expects three parameters: *self*, *args*, *kwargs* where
   *kwargs* is a dictionary of all the keyword arguments or possibly `NULL`
   if there are no keyword arguments.  The parameters are typically processed
   using `PyArg_ParseTupleAndKeywords`.

**`METH_FASTCALL`**

   Fast calling convention supporting only positional arguments.
   The methods have the type `PyCFunctionFast`.
   The first parameter is *self*, the second parameter is a C array
   of `PyObject*` values indicating the arguments and the third
   parameter is the number of arguments (the length of the array).

   New in version 3.7

   Changed in version 3.10

      `METH_FASTCALL` is now part of the `stable ABI`.

`METH_FASTCALL | METH_KEYWORDS`
   Extension of `METH_FASTCALL` supporting also keyword arguments,
   with methods of type `PyCFunctionFastWithKeywords`.
   Keyword arguments are passed the same way as in the
   `vectorcall protocol`:
   there is an additional fourth `PyObject*` parameter
   which is a tuple representing the names of the keyword arguments
   (which are guaranteed to be strings)
   or possibly `NULL` if there are no keywords.  The values of the keyword
   arguments are stored in the *args* array, after the positional arguments.

   New in version 3.7

**`METH_METHOD`**

   Can only be used in the combination with other flags:
   `METH_METHOD | METH_FASTCALL | METH_KEYWORDS`.

`METH_METHOD | METH_FASTCALL | METH_KEYWORDS`
   Extension of `METH_FASTCALL | METH_KEYWORDS`
   supporting the *defining class*, that is,
   the class that contains the method in question.
   The defining class might be a superclass of `Py_TYPE(self)`.

   The method needs to be of type `PyCMethod`, the same as for
   `METH_FASTCALL | METH_KEYWORDS` with `defining_class` argument added after
   `self`.

   New in version 3.9

**`METH_NOARGS`**

   Methods without parameters don't need to check whether arguments are given if
   they are listed with the `METH_NOARGS` flag.  They need to be of type
   `PyCFunction`.  The first parameter is typically named *self* and will
   hold a reference to the module or object instance.  In all cases the second
   parameter will be `NULL`.

   The function must have 2 parameters. Since the second parameter is unused,
   `Py_UNUSED` can be used to prevent a compiler warning.

**`METH_O`**

   Methods with a single object argument can be listed with the `METH_O`
   flag, instead of invoking `PyArg_ParseTuple` with a `"O"` argument.
   They have the type `PyCFunction`, with the *self* parameter, and a
   `PyObject*` parameter representing the single argument.

These two constants are not used to indicate the calling convention but the
binding when used with methods of classes.  These may not be used for functions
defined for modules.  At most one of these flags may be set for any given
method.

**`METH_CLASS`**

   The method will be passed the type object as the first parameter rather
   than an instance of the type.  This is used to create *class methods*,
   similar to what is created when using the `classmethod` built-in
   decorator.

**`METH_STATIC`**

   The method will be passed `NULL` as the first parameter rather than an
   instance of the type.  This is used to create *static methods*, similar to
   what is created when using the `staticmethod` built-in decorator.

One other constant controls whether a method is loaded in place of another
definition with the same method name.

**`METH_COEXIST`**

   The method will be loaded in place of existing definitions.  Without
   *METH_COEXIST*, the default is to skip repeated definitions.  Since slot
   wrappers are loaded before the method table, the existence of a
   *sq_contains* slot, for example, would generate a wrapped method named
   `object.__contains__` and preclude the loading of a corresponding
   PyCFunction with the same name.  With the flag defined, the PyCFunction
   will be loaded in place of the wrapper object and will co-exist with the
   slot.  This is helpful because calls to PyCFunctions are optimized more
   than wrapper object calls.

**`PyTypeObject PyCMethod_Type`**

   The type object corresponding to Python C method objects. This is
   available as `types.BuiltinMethodType` in the Python layer.

**`int PyCMethod_Check(PyObject *op)`**

   Return true if *op* is an instance of the `PyCMethod_Type` type
   or a subtype of it. This function always succeeds.

**`int PyCMethod_CheckExact(PyObject *op)`**

   This is the same as `PyCMethod_Check`, but does not account for
   subtypes.

**`PyObject * PyCMethod_New(PyMethodDef *ml, PyObject *self, PyObject *module, PyTypeObject *cls)`**

   Turn *ml* into a Python `callable` object.
   The caller must ensure that *ml* outlives the `callable`.
   Typically, *ml* is defined as a static variable.

   The *self* parameter will be passed as the *self* argument
   to the C function in `ml->ml_meth` when invoked.
   *self* can be `NULL`.

   The `callable` object's `__module__` attribute
   can be set from the given *module* argument.
   *module* should be a Python string,
   which will be used as name of the module the function is defined in.
   If unavailable, it can be set to `None` or `NULL`.

   **See also:** `function.__module__`

   The *cls* parameter will be passed as the *defining_class*
   argument to the C function.
   Must be set if `METH_METHOD` is set on `ml->ml_flags`.

   New in version 3.9

**`PyTypeObject PyCFunction_Type`**

   The type object corresponding to Python C function objects. This is
   available as `types.BuiltinFunctionType` in the Python layer.

**`int PyCFunction_Check(PyObject *op)`**

   Return true if *op* is an instance of the `PyCFunction_Type` type
   or a subtype of it. This function always succeeds.

**`int PyCFunction_CheckExact(PyObject *op)`**

   This is the same as `PyCFunction_Check`, but does not account for
   subtypes.

**`PyObject * PyCFunction_NewEx(PyMethodDef *ml, PyObject *self, PyObject *module)`**

   Equivalent to `PyCMethod_New(ml, self, module, NULL)`.

**`PyObject * PyCFunction_New(PyMethodDef *ml, PyObject *self)`**

   Equivalent to `PyCMethod_New(ml, self, NULL, NULL)`.

**`int PyCFunction_GetFlags(PyObject *func)`**

   Get the function's flags on *func* as they were passed to
   `PyMethodDef.ml_flags`.

   If *func* is not a C function object, this fails with an exception.
   *func* must not be `NULL`.

   This function returns the function's flags on success, and `-1` with an
   exception set on failure.

**`int PyCFunction_GET_FLAGS(PyObject *func)`**

   This is the same as `PyCFunction_GetFlags`, but without error
   or type checking.

**`PyCFunction PyCFunction_GetFunction(PyObject *func)`**

   Get the function pointer on *func* as it was passed to
   `PyMethodDef.ml_meth`.

   If *func* is not a C function object, this fails with an exception.
   *func* must not be `NULL`.

   This function returns the function pointer on success, and `NULL` with an
   exception set on failure.

**`int PyCFunction_GET_FUNCTION(PyObject *func)`**

   This is the same as `PyCFunction_GetFunction`, but without error
   or type checking.

**`PyObject *PyCFunction_GetSelf(PyObject *func)`**

   Get the "self" object on *func*. This is the object that would be passed
   to the first argument of a `PyCFunction`. For C function objects
   created through a `PyMethodDef` on a `PyModuleDef`, this
   is the resulting module object.

   If *func* is not a C function object, this fails with an exception.
   *func* must not be `NULL`.

   This function returns a `borrowed reference` to the "self" object
   on success, and `NULL` with an exception set on failure.

**`PyObject *PyCFunction_GET_SELF(PyObject *func)`**

   This is the same as `PyCFunction_GetSelf`, but without error or
   type checking.

**`PyTypeObject *PyCFunction_GET_CLASS(PyObject *func)`**

   Return a `borrowed reference` to the defining class of *func* if
   its `PyMethodDef.ml_flags` includes `METH_METHOD`.
   Otherwise, return `NULL` without setting an exception.

   *func* must be a C function object and must not be `NULL`.
   This function does not perform error or type checking.

   New in version 3.9

---
Source: Python documentation, https://docs.python.org/3/c-api/structures.html. Licence: PSF License 2, examples 0BSD.
