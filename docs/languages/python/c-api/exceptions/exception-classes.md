# Exception Handling: Exception Classes

**`PyObject* PyErr_NewException(const char *name, PyObject *base, PyObject *dict)`**

   This utility function creates and returns a new exception class. The *name*
   argument must be the name of the new exception, a C string of the form
   `module.classname`.  The *base* and *dict* arguments are normally `NULL`.
   This creates a class object derived from `Exception` (accessible in C as
   `PyExc_Exception`).

   The `type.__module__` attribute of the new class is set to the first part (up
   to the last dot) of the *name* argument, and the class name is set to the last
   part (after the last dot).  The *base* argument can be used to specify alternate
   base classes; it can either be only one class or a tuple of classes. The *dict*
   argument can be used to specify a dictionary of class variables and methods.

**`PyObject* PyErr_NewExceptionWithDoc(const char *name, const char *doc, PyObject *base, PyObject *dict)`**

   Same as `PyErr_NewException`, except that the new exception class can
   easily be given a docstring: If *doc* is non-`NULL`, it will be used as the
   docstring for the exception class.

   New in version 3.2

**`int PyExceptionClass_Check(PyObject *ob)`**

   Return non-zero if *ob* is an exception class, zero otherwise. This function always succeeds.

**`const char *PyExceptionClass_Name(PyObject *ob)`**

   Return `PyTypeObject.tp_name` of the exception class *ob*.

**`PyException_HEAD`**

   This is a macro including the base fields for an
   exception object.

   This was included in Python's C API by mistake and is not designed for use
   in extensions. For creating custom exception objects, use
   `PyErr_NewException` or otherwise create a class inheriting from
   `PyExc_BaseException`.

---
Source: Python documentation, https://docs.python.org/3/c-api/exceptions.html. Licence: PSF License 2, examples 0BSD.
