# Module Objects: Support functions

The following functions are provided to help initialize a module object.
They are intended for a module's execution slot (`Py_mod_exec`),
the initialization function for legacy `single-phase initialization`,
or code that creates modules dynamically.

**`int PyModule_AddObjectRef(PyObject *module, const char *name, PyObject *value)`**

   Add an object to *module* as *name*.  This is a convenience function which
   can be used from the module's initialization function.

   On success, return `0`. On error, raise an exception and return `-1`.

   Example usage:

```python
static int
add_spam(PyObject *module, int value)
{
    PyObject *obj = PyLong_FromLong(value);
    if (obj == NULL) {
        return -1;
    }
    int res = PyModule_AddObjectRef(module, "spam", obj);
    Py_DECREF(obj);
    return res;
 }
```

   To be convenient, the function accepts `NULL` *value* with an exception
   set. In this case, return `-1` and just leave the raised exception
   unchanged.

   The example can also be written without checking explicitly if *obj* is
   `NULL`:

```python
static int
add_spam(PyObject *module, int value)
{
    PyObject *obj = PyLong_FromLong(value);
    int res = PyModule_AddObjectRef(module, "spam", obj);
    Py_XDECREF(obj);
    return res;
 }
```

   Note that `Py_XDECREF()` should be used instead of `Py_DECREF()` in
   this case, since *obj* can be `NULL`.

   The number of different *name* strings passed to this function
   should be kept small, usually by only using statically allocated strings
   as *name*.
   For names that aren't known at compile time, prefer calling
   `PyUnicode_FromString` and `PyObject_SetAttr` directly.
   For more details, see `PyUnicode_InternFromString`, which may be
   used internally to create a key object.

   New in version 3.10

**`int PyModule_Add(PyObject *module, const char *name, PyObject *value)`**

   Similar to `PyModule_AddObjectRef`, but "`steals`"
   a reference to *value* (even on error).
   It can be called with a result of function that returns a new reference
   without bothering to check its result or even saving it to a variable.

   Example usage:

```python
if (PyModule_Add(module, "spam", PyBytes_FromString(value)) < 0) {
    goto error;
}
```

   New in version 3.13

**`int PyModule_AddObject(PyObject *module, const char *name, PyObject *value)`**

   Similar to `PyModule_AddObjectRef`, but `steals`
   a reference to *value* on success (if it returns `0`).

   The new `PyModule_Add` or `PyModule_AddObjectRef`
   functions are recommended, since it is
   easy to introduce reference leaks by misusing the
   `PyModule_AddObject` function.

   **Note:**

      Unlike other functions that steal references, `PyModule_AddObject()`
      only releases the reference to *value* **on success**.

      This means that its return value must be checked, and calling code must
      `Py_XDECREF` *value* manually on error.

   Example usage:

```python
PyObject *obj = PyBytes_FromString(value);
if (PyModule_AddObject(module, "spam", obj) < 0) {
    // If 'obj' is not NULL and PyModule_AddObject() failed,
    // 'obj' strong reference must be deleted with Py_XDECREF().
    // If 'obj' is NULL, Py_XDECREF() does nothing.
    Py_XDECREF(obj);
    goto error;
}
// PyModule_AddObject() stole a reference to obj:
// Py_XDECREF(obj) is not needed here.
```

**`int PyModule_AddIntConstant(PyObject *module, const char *name, long value)`**

   Add an integer constant to *module* as *name*.  This convenience function can be
   used from the module's initialization function.
   Return `-1` with an exception set on error, `0` on success.

   This is a convenience function that calls `PyLong_FromLong` and
   `PyModule_AddObjectRef`; see their documentation for details.

**`int PyModule_AddStringConstant(PyObject *module, const char *name, const char *value)`**

   Add a string constant to *module* as *name*.  This convenience function can be
   used from the module's initialization function.  The string *value* must be
   `NULL`-terminated.
   Return `-1` with an exception set on error, `0` on success.

   This is a convenience function that calls
   `PyUnicode_InternFromString` and `PyModule_AddObjectRef`;
   see their documentation for details.

**`PyModule_AddIntMacro(module, macro)`**

   Add an int constant to *module*. The name and the value are taken from
   *macro*. For example `PyModule_AddIntMacro(module, AF_INET)` adds the int
   constant *AF_INET* with the value of *AF_INET* to *module*.
   Return `-1` with an exception set on error, `0` on success.

**`PyModule_AddStringMacro(module, macro)`**

   Add a string constant to *module*.

**`int PyModule_AddType(PyObject *module, PyTypeObject *type)`**

   Add a type object to *module*.
   The type object is finalized by calling internally `PyType_Ready`.
   The name of the type object is taken from the last component of
   `PyTypeObject.tp_name` after dot.
   Return `-1` with an exception set on error, `0` on success.

   New in version 3.9

**`int PyModule_AddFunctions(PyObject *module, PyMethodDef *functions)`**

   Add the functions from the `NULL` terminated *functions* array to *module*.
   Refer to the `PyMethodDef` documentation for details on individual
   entries (due to the lack of a shared module namespace, module level
   "functions" implemented in C typically receive the module as their first
   parameter, making them similar to instance methods on Python classes).

   This function is called automatically when creating a module from
   `PyModuleDef` (such as when using `multi-phase-initialization`,
   `PyModule_Create`, or `PyModule_FromDefAndSpec`).
   Some module authors may prefer defining functions in multiple
   `PyMethodDef` arrays; in that case they should call this function
   directly.

   The *functions* array must be statically allocated (or otherwise guaranteed
   to outlive the module object).

   New in version 3.5

**`int PyModule_SetDocString(PyObject *module, const char *docstring)`**

   Set the docstring for *module* to *docstring*.
   This function is called automatically when creating a module from
   `PyModuleDef` (such as when using `multi-phase-initialization`,
   `PyModule_Create`, or `PyModule_FromDefAndSpec`).

   Return `0` on success.
   Return `-1` with an exception set on error.

   New in version 3.5

**`int PyUnstable_Module_SetGIL(PyObject *module, void *gil)`**

   Indicate that *module* does or does not support running without the global
   interpreter lock (GIL), using one of the values from
   `Py_mod_gil`. It must be called during *module*'s initialization
   function when using `single-phase-initialization`.
   If this function is not called during module initialization, the
   import machinery assumes the module does not support running without the
   GIL. This function is only available in Python builds configured with
   Return `-1` with an exception set on error, `0` on success.

   New in version 3.13

### Module lookup (single-phase initialization)

The legacy `single-phase initialization`
initialization scheme creates singleton modules that can be looked up
in the context of the current interpreter. This allows the module object to be
retrieved later with only a reference to the module definition.

These functions will not work on modules created using multi-phase initialization,
since multiple such modules can be created from a single definition.

**`PyObject* PyState_FindModule(PyModuleDef *def)`**

   Returns the module object that was created from *def* for the current interpreter.
   This method requires that the module object has been attached to the interpreter state with
   `PyState_AddModule` beforehand. In case the corresponding module object is not
   found or has not been attached to the interpreter state yet, it returns `NULL`.

**`int PyState_AddModule(PyObject *module, PyModuleDef *def)`**

   Attaches the module object passed to the function to the interpreter state. This allows
   the module object to be accessible via `PyState_FindModule`.

   Only effective on modules created using single-phase initialization.

   Python calls `PyState_AddModule` automatically after importing a module
   that uses `single-phase initialization`,
   so it is unnecessary (but harmless) to call it from module initialization
   code. An explicit call is needed only if the module's own init code
   subsequently calls `PyState_FindModule`.
   The function is mainly intended for implementing alternative import
   mechanisms (either by calling it directly, or by referring to its
   implementation for details of the required state updates).

   If a module was attached previously using the same *def*, it is replaced
   by the new *module*.

   The caller must have an `attached thread state`.

   Return `-1` with an exception set on error, `0` on success.

   New in version 3.3

**`int PyState_RemoveModule(PyModuleDef *def)`**

   Removes the module object created from *def* from the interpreter state.
   Return `-1` with an exception set on error, `0` on success.

   The caller must have an `attached thread state`.

   New in version 3.3

---
Source: Python documentation, https://docs.python.org/3/c-api/module.html. Licence: PSF License 2, examples 0BSD.
