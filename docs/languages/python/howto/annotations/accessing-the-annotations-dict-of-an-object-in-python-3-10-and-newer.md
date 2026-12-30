# Annotations best practices: Accessing The Annotations Dict Of An Object In Python 3.10 And Newer

Python 3.10 adds a new function to the standard library:
`inspect.get_annotations`.  In Python versions 3.10
through 3.13, calling this function is the best practice for
accessing the annotations dict of any object that supports
annotations.  This function can also "un-stringize"
stringized annotations for you.

In Python 3.14, there is a new `annotationlib` module
with functionality for working with annotations. This
includes a `annotationlib.get_annotations` function,
which supersedes `inspect.get_annotations`.

If for some reason `inspect.get_annotations` isn't
viable for your use case, you may access the
`__annotations__` data member manually.  Best practice
for this changed in Python 3.10 as well: as of Python 3.10,
`o.__annotations__` is guaranteed to *always* work
on Python functions, classes, and modules.  If you're
certain the object you're examining is one of these three
*specific* objects, you may simply use `o.__annotations__`
to get at the object's annotations dict.

However, other types of callables--for example,
callables created by `functools.partial`--may
not have an `__annotations__` attribute defined.  When
accessing the `__annotations__` of a possibly unknown
object,  best practice in Python versions 3.10 and
newer is to call `getattr` with three arguments,
for example `getattr(o, '__annotations__', None)`.

Before Python 3.10, accessing `__annotations__` on a class that
defines no annotations but that has a parent class with
annotations would return the parent's `__annotations__`.
In Python 3.10 and newer, the child class's annotations
will be an empty dict instead.

---
Source: Python documentation, https://docs.python.org/3/howto/annotations.html. Licence: PSF License 2, examples 0BSD.
