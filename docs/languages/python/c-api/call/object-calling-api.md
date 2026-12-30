# Call Protocol: Object Calling API

Various functions are available for calling a Python object.
Each converts its arguments to a convention supported by the called object –
either *tp_call* or vectorcall.
In order to do as little conversion as possible, pick one that best fits
the format of data you have available.

The following table summarizes the available functions;
please see individual documentation for details.

+------------------------------------------+------------------+--------------------+---------------+
| Function                                 | callable         | args               | kwargs        |
+==========================================+==================+====================+===============+
| `PyObject_Call`                  | `PyObject *`   | tuple              | dict/`NULL` |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_CallNoArgs`            | `PyObject *`   | ---                | ---           |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_CallOneArg`            | `PyObject *`   | 1 object           | ---           |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_CallObject`            | `PyObject *`   | tuple/`NULL`     | ---           |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_CallFunction`          | `PyObject *`   | format             | ---           |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_CallMethod`            | obj + `char*`  | format             | ---           |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_CallFunctionObjArgs`   | `PyObject *`   | variadic           | ---           |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_CallMethodObjArgs`     | obj + name       | variadic           | ---           |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_CallMethodNoArgs`      | obj + name       | ---                | ---           |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_CallMethodOneArg`      | obj + name       | 1 object           | ---           |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_Vectorcall`            | `PyObject *`   | vectorcall         | vectorcall    |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_VectorcallDict`        | `PyObject *`   | vectorcall         | dict/`NULL` |
+------------------------------------------+------------------+--------------------+---------------+
| `PyObject_VectorcallMethod`      | arg + name       | vectorcall         | vectorcall    |
+------------------------------------------+------------------+--------------------+---------------+

**`PyObject* PyObject_Call(PyObject *callable, PyObject *args, PyObject *kwargs)`**

   Call a callable Python object *callable*, with arguments given by the
   tuple *args*, and named arguments given by the dictionary *kwargs*.

   *args* must not be *NULL*; use an empty tuple if no arguments are needed.
   If no named arguments are needed, *kwargs* can be *NULL*.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

   This is the equivalent of the Python expression:
   `callable(*args, **kwargs)`.

**`PyObject* PyObject_CallNoArgs(PyObject *callable)`**

   Call a callable Python object *callable* without any arguments. It is the
   most efficient way to call a callable Python object without any argument.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

   New in version 3.9

**`PyObject* PyObject_CallOneArg(PyObject *callable, PyObject *arg)`**

   Call a callable Python object *callable* with exactly 1 positional argument
   *arg* and no keyword arguments.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

   New in version 3.9

**`PyObject* PyObject_CallObject(PyObject *callable, PyObject *args)`**

   Call a callable Python object *callable*, with arguments given by the
   tuple *args*.  If no arguments are needed, then *args* can be *NULL*.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

   This is the equivalent of the Python expression: `callable(*args)`.

**`PyObject* PyObject_CallFunction(PyObject *callable, const char *format, ...)`**

   Call a callable Python object *callable*, with a variable number of C arguments.
   The C arguments are described using a `Py_BuildValue` style format
   string.  The format can be *NULL*, indicating that no arguments are provided.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

   This is the equivalent of the Python expression: `callable(*args)`.

   Note that if you only pass `PyObject *` args,
   `PyObject_CallFunctionObjArgs` is a faster alternative.

   Changed in version 3.4
      The type of *format* was changed from `char *`.

**`PyObject* PyObject_CallMethod(PyObject *obj, const char *name, const char *format, ...)`**

   Call the method named *name* of object *obj* with a variable number of C
   arguments.  The C arguments are described by a `Py_BuildValue` format
   string that should produce a tuple.

   The format can be *NULL*, indicating that no arguments are provided.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

   This is the equivalent of the Python expression:
   `obj.name(arg1, arg2, ...)`.

   Note that if you only pass `PyObject *` args,
   `PyObject_CallMethodObjArgs` is a faster alternative.

   Changed in version 3.4
      The types of *name* and *format* were changed from `char *`.

**`PyObject* PyObject_CallFunctionObjArgs(PyObject *callable, ...)`**

   Call a callable Python object *callable*, with a variable number of
   `PyObject *` arguments.  The arguments are provided as a variable number
   of parameters followed by *NULL*.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

   This is the equivalent of the Python expression:
   `callable(arg1, arg2, ...)`.

**`PyObject* PyObject_CallMethodObjArgs(PyObject *obj, PyObject *name, ...)`**

   Call a method of the Python object *obj*, where the name of the method is given as a
   Python string object in *name*.  It is called with a variable number of
   `PyObject *` arguments.  The arguments are provided as a variable number
   of parameters followed by *NULL*.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

**`PyObject* PyObject_CallMethodNoArgs(PyObject *obj, PyObject *name)`**

   Call a method of the Python object *obj* without arguments,
   where the name of the method is given as a Python string object in *name*.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

   New in version 3.9

**`PyObject* PyObject_CallMethodOneArg(PyObject *obj, PyObject *name, PyObject *arg)`**

   Call a method of the Python object *obj* with a single positional argument
   *arg*, where the name of the method is given as a Python string object in
   *name*.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

   New in version 3.9

**`PyObject* _PyObject_Vectorcall(PyObject *callable, PyObject *const *args, size_t nargsf, PyObject *kwnames)`**

**`PyObject* PyObject_Vectorcall(PyObject *callable, PyObject *const *args, size_t nargsf, PyObject *kwnames)`**

   Call a callable Python object *callable*.
   The arguments are the same as for `vectorcallfunc`.
   If *callable* supports vectorcall_, this directly calls
   the vectorcall function stored in *callable*.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

   New in version 3.8 as `_PyObject_Vectorcall`

   Changed in version 3.9

      Renamed to the current name, without the leading underscore.
      The old provisional name is `soft deprecated`.

**`PyObject* PyObject_VectorcallDict(PyObject *callable, PyObject *const *args, size_t nargsf, PyObject *kwdict)`**

   Call *callable* with positional arguments passed exactly as in the vectorcall_ protocol,
   but with keyword arguments passed as a dictionary *kwdict*.
   The *args* array contains only the positional arguments.

   Regardless of which protocol is used internally,
   a conversion of arguments needs to be done.
   Therefore, this function should only be used if the caller
   already has a dictionary ready to use for the keyword arguments,
   but not a tuple for the positional arguments.

   New in version 3.9

**`PyObject* PyObject_VectorcallMethod(PyObject *name, PyObject *const *args, size_t nargsf, PyObject *kwnames)`**

   Call a method using the vectorcall calling convention. The name of the method
   is given as a Python string *name*. The object whose method is called is
   *args[0]*, and the *args* array starting at *args[1]* represents the arguments
   of the call. There must be at least one positional argument.
   *nargsf* is the number of positional arguments including *args[0]*,
   plus `PY_VECTORCALL_ARGUMENTS_OFFSET` if the value of `args[0]` may
   temporarily be changed. Keyword arguments can be passed just like in
   `PyObject_Vectorcall`.

   If the object has the `Py_TPFLAGS_METHOD_DESCRIPTOR` feature,
   this will call the unbound method object with the full
   *args* vector as arguments.

   Return the result of the call on success, or raise an exception and return
   *NULL* on failure.

   New in version 3.9

---
Source: Python documentation, https://docs.python.org/3/c-api/call.html. Licence: PSF License 2, examples 0BSD.
