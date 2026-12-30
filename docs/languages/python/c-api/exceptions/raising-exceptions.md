# Exception Handling: Raising exceptions

These functions help you set the current thread's error indicator.
For convenience, some of these functions will always return a
`NULL` pointer for use in a `return` statement.

**`void PyErr_SetString(PyObject *type, const char *message)`**

   This is the most common way to set the error indicator.  The first argument
   specifies the exception type; it is normally one of the standard exceptions,
   e.g. `PyExc_RuntimeError`.  You need not create a new
   `strong reference` to it (e.g. with `Py_INCREF`).
   The second argument is an error message; it is decoded from `'utf-8'`.

**`void PyErr_SetObject(PyObject *type, PyObject *value)`**

   This function is similar to `PyErr_SetString` but lets you specify an
   arbitrary Python object for the "value" of the exception.

**`PyObject* PyErr_Format(PyObject *exception, const char *format, ...)`**

   This function sets the error indicator and returns `NULL`.  *exception*
   should be a Python exception class.  The *format* and subsequent
   parameters help format the error message; they have the same meaning and
   values as in `PyUnicode_FromFormat`. *format* is an ASCII-encoded
   string.

**`PyObject* PyErr_FormatV(PyObject *exception, const char *format, va_list vargs)`**

   Same as `PyErr_Format`, but taking a `va_list` argument rather
   than a variable number of arguments.

   New in version 3.5

**`void PyErr_SetNone(PyObject *type)`**

   This is a shorthand for `PyErr_SetObject(type, Py_None)`.

**`int PyErr_BadArgument()`**

   This is a shorthand for `PyErr_SetString(PyExc_TypeError, message)`, where
   *message* indicates that a built-in operation was invoked with an illegal
   argument.  It is mostly for internal use.

**`PyObject* PyErr_NoMemory()`**

   This is a shorthand for `PyErr_SetNone(PyExc_MemoryError)`; it returns `NULL`
   so an object allocation function can write `return PyErr_NoMemory();` when it
   runs out of memory.

**`PyObject* PyErr_SetFromErrno(PyObject *type)`**

   This is a convenience function to raise an exception when a C library function
   has returned an error and set the C variable `errno`.  It constructs a
   tuple object whose first item is the integer `errno` value and whose
   second item is the corresponding error message (gotten from `strerror`),
   and then calls `PyErr_SetObject(type, object)`.  On Unix, when the
   `errno` value is `EINTR`, indicating an interrupted system call,
   this calls `PyErr_CheckSignals`, and if that set the error indicator,
   leaves it set to that.  The function always returns `NULL`, so a wrapper
   function around a system call can write `return PyErr_SetFromErrno(type);`
   when the system call returns an error.

**`PyObject* PyErr_SetFromErrnoWithFilenameObject(PyObject *type, PyObject *filenameObject)`**

   Similar to `PyErr_SetFromErrno`, with the additional behavior that if
   *filenameObject* is not `NULL`, it is passed to the constructor of *type* as
   a third parameter.  In the case of `OSError` exception,
   this is used to define the `filename` attribute of the
   exception instance.

**`PyObject* PyErr_SetFromErrnoWithFilenameObjects(PyObject *type, PyObject *filenameObject, PyObject *filenameObject2)`**

   Similar to `PyErr_SetFromErrnoWithFilenameObject`, but takes a second
   filename object, for raising errors when a function that takes two filenames
   fails.

   New in version 3.4

**`PyObject* PyErr_SetFromErrnoWithFilename(PyObject *type, const char *filename)`**

   Similar to `PyErr_SetFromErrnoWithFilenameObject`, but the filename
   is given as a C string.  *filename* is decoded from the `filesystem
   encoding and error handler`.

**`PyObject* PyErr_SetFromWindowsErr(int ierr)`**

   This is a convenience function to raise `OSError`. If called with
   *ierr* of `0`, the error code returned by a call to `GetLastError`
   is used instead.  It calls the Win32 function `FormatMessage` to retrieve
   the Windows description of error code given by *ierr* or `GetLastError`,
   then it constructs a `OSError` object with the `OSError.winerror`
   attribute set to the error code, the `OSError.strerror` attribute
   set to the corresponding error message (gotten from
   `FormatMessage`), and then calls ``PyErr_SetObject(PyExc_OSError,
   object)`. This function always returns `NULL``.

**`PyObject* PyErr_SetExcFromWindowsErr(PyObject *type, int ierr)`**

   Similar to `PyErr_SetFromWindowsErr`, with an additional parameter
   specifying the exception type to be raised.

**`PyObject* PyErr_SetFromWindowsErrWithFilename(int ierr, const char *filename)`**

   Similar to `PyErr_SetFromWindowsErr`, with the additional behavior
   that if *filename* is not `NULL`, it is decoded from the filesystem
   encoding (`os.fsdecode`) and passed to the constructor of
   `OSError` as a third parameter to be used to define the
   `filename` attribute of the exception instance.

**`PyObject* PyErr_SetExcFromWindowsErrWithFilenameObject(PyObject *type, int ierr, PyObject *filename)`**

   Similar to `PyErr_SetExcFromWindowsErr`, with the additional behavior
   that if *filename* is not `NULL`, it is passed to the constructor of
   `OSError` as a third parameter to be used to define the
   `filename` attribute of the exception instance.

**`PyObject* PyErr_SetExcFromWindowsErrWithFilenameObjects(PyObject *type, int ierr, PyObject *filename, PyObject *filename2)`**

   Similar to `PyErr_SetExcFromWindowsErrWithFilenameObject`,
   but accepts a second filename object.

   New in version 3.4

**`PyObject* PyErr_SetExcFromWindowsErrWithFilename(PyObject *type, int ierr, const char *filename)`**

   Similar to `PyErr_SetFromWindowsErrWithFilename`, with an additional
   parameter specifying the exception type to be raised.

**`PyObject* PyErr_SetImportError(PyObject *msg, PyObject *name, PyObject *path)`**

   This is a convenience function to raise `ImportError`. *msg* will be
   set as the exception's message string. *name* and *path*, both of which can
   be `NULL`, will be set as the `ImportError`'s respective `name`
   and `path` attributes.

   New in version 3.3

**`PyObject* PyErr_SetImportErrorSubclass(PyObject *exception, PyObject *msg, PyObject *name, PyObject *path)`**

   Much like `PyErr_SetImportError` but this function allows for
   specifying a subclass of `ImportError` to raise.

   New in version 3.6

**`void PyErr_SyntaxLocationObject(PyObject *filename, int lineno, int col_offset)`**

   Set file, line, and offset information for the current exception.  If the
   current exception is not a `SyntaxError`, then it sets additional
   attributes, which make the exception printing subsystem think the exception
   is a `SyntaxError`.

   New in version 3.4

**`void PyErr_RangedSyntaxLocationObject(PyObject *filename, int lineno, int col_offset, int end_lineno, int end_col_offset)`**

   Similar to `PyErr_SyntaxLocationObject`, but also sets the
   *end_lineno* and *end_col_offset* information for the current exception.

   New in version 3.10

**`void PyErr_SyntaxLocationEx(const char *filename, int lineno, int col_offset)`**

   Like `PyErr_SyntaxLocationObject`, but *filename* is a byte string
   decoded from the `filesystem encoding and error handler`.

   New in version 3.2

**`void PyErr_SyntaxLocation(const char *filename, int lineno)`**

   Like `PyErr_SyntaxLocationEx`, but the *col_offset* parameter is
   omitted.

**`void PyErr_BadInternalCall()`**

   This is a shorthand for `PyErr_SetString(PyExc_SystemError, message)`,
   where *message* indicates that an internal operation (e.g. a Python/C API
   function) was invoked with an illegal argument.  It is mostly for internal
   use.

**`PyObject *PyErr_ProgramTextObject(PyObject *filename, int lineno)`**

   Get the source line in *filename* at line *lineno*. *filename* should be a
   Python `str` object.

   On success, this function returns a Python string object with the found line.
   On failure, this function returns `NULL` without an exception set.

**`PyObject *PyErr_ProgramText(const char *filename, int lineno)`**

   Similar to `PyErr_ProgramTextObject`, but *filename* is a
   `const char *`, which is decoded with the
   `filesystem encoding and error handler`, instead of a
   Python object reference.

---
Source: Python documentation, https://docs.python.org/3/c-api/exceptions.html. Licence: PSF License 2, examples 0BSD.
