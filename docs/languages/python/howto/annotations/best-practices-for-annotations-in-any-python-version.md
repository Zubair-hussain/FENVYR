# Annotations best practices: Best Practices For __annotations__ In Any Python Version

* You should avoid assigning to the `__annotations__` member
  of objects directly.  Let Python manage setting `__annotations__`.

* If you do assign directly to the `__annotations__` member
  of an object, you should always set it to a `dict` object.

* You should avoid accessing `__annotations__` directly on any object.
  Instead, use `annotationlib.get_annotations` (Python 3.14+)
  or `inspect.get_annotations` (Python 3.10+).

* If you do directly access the `__annotations__` member
  of an object, you should ensure that it's a
  dictionary before attempting to examine its contents.

* You should avoid modifying `__annotations__` dicts.

* You should avoid deleting the `__annotations__` attribute
  of an object.

---
Source: Python documentation, https://docs.python.org/3/howto/annotations.html. Licence: PSF License 2, examples 0BSD.
