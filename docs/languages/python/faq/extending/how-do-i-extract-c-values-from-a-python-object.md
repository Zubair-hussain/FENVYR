# Extending/Embedding FAQ: How do I extract C values from a Python object?

That depends on the object's type.  If it's a tuple, `PyTuple_Size`
returns its length and `PyTuple_GetItem` returns the item at a specified
index.  Lists have similar functions, `PyList_Size` and
`PyList_GetItem`.

For bytes, `PyBytes_Size` returns its length and
`PyBytes_AsStringAndSize` provides a pointer to its value and its
length.  Note that Python bytes objects may contain null bytes so C's
`strlen` should not be used.

To test the type of an object, first make sure it isn't `NULL`, and then use
`PyBytes_Check`, `PyTuple_Check`, `PyList_Check`, etc.

There is also a high-level API to Python objects which is provided by the
so-called 'abstract' interface -- read `Include/abstract.h` for further
details.  It allows interfacing with any kind of Python sequence using calls
like `PySequence_Length`, `PySequence_GetItem`, etc. as well
as many other useful protocols such as numbers (`PyNumber_Index` et
al.) and mappings in the PyMapping APIs.

---
Source: Python documentation, https://docs.python.org/3/faq/extending.html. Licence: PSF License 2, examples 0BSD.
