# Annotations best practices: __annotations__ Quirks

In all versions of Python 3, function
objects lazy-create an annotations dict if no annotations
are defined on that object.  You can delete the `__annotations__`
attribute using `del fn.__annotations__`, but if you then
access `fn.__annotations__` the object will create a new empty dict
that it will store and return as its annotations.  Deleting the
annotations on a function before it has lazily created its annotations
dict will throw an `AttributeError`; using `del fn.__annotations__`
twice in a row is guaranteed to always throw an `AttributeError`.

Everything in the above paragraph also applies to class and module
objects in Python 3.10 and newer.

In all versions of Python 3, you can set `__annotations__`
on a function object to `None`.  However, subsequently
accessing the annotations on that object using `fn.__annotations__`
will lazy-create an empty dictionary as per the first paragraph of
this section.  This is *not* true of modules and classes, in any Python
version; those objects permit setting `__annotations__` to any
Python value, and will retain whatever value is set.

If Python stringizes your annotations for you
(using `from __future__ import annotations`), and you
specify a string as an annotation, the string will
itself be quoted.  In effect the annotation is quoted
*twice.*  For example:

```python
from __future__ import annotations
def foo(a: "str"): pass

print(foo.__annotations__)
```

This prints `{'a': "'str'"}`.  This shouldn't really be considered
a "quirk"; it's mentioned here simply because it might be surprising.

If you use a class with a custom metaclass and access `__annotations__`
on the class, you may observe unexpected behavior; see
`749` for some examples. You can avoid these
quirks by using `annotationlib.get_annotations` on Python 3.14+ or
`inspect.get_annotations` on Python 3.10+.

**Note:**

   On Python 3.14 and later, annotations are evaluated lazily (see
   `649` and `749`), and how the annotations dict is stored in
   the class's `type.__dict__` is a private implementation detail.
   Reading `cls.__dict__.get('__annotations__', None)` may therefore
   return `None` even when the class has annotations. On these versions,
   always use `annotationlib.get_annotations` (or
   `inspect.get_annotations`) rather than accessing
   `type.__dict__` directly.

Only on Python 3.9 and earlier, where neither function is available, can you
avoid these bugs by reading the annotations from the class's
`type.__dict__` (for example, `cls.__dict__.get('__annotations__', None)`).

In some versions of Python, instances of classes may have an `__annotations__`
attribute. However, this is not supported functionality. If you need the
annotations of an instance, you can use `type` to access its class
(for example, `annotationlib.get_annotations(type(myinstance))` on Python 3.14+).

---
Source: Python documentation, https://docs.python.org/3/howto/annotations.html. Licence: PSF License 2, examples 0BSD.
