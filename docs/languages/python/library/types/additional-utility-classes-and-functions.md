# types --- Dynamic type creation and names for built-in types: Additional Utility Classes and Functions

**`SimpleNamespace`**

   A simple `object` subclass that provides attribute access to its
   namespace, as well as a meaningful repr.

   Unlike `object`, with `SimpleNamespace` you can add and remove
   attributes.

   `SimpleNamespace` objects may be initialized
   in the same way as `dict`: either with keyword arguments,
   with a single positional argument, or with both.
   When initialized with keyword arguments,
   those are directly added to the underlying namespace.
   Alternatively, when initialized with a positional argument,
   the underlying namespace will be updated with key-value pairs
   from that argument (either a mapping object or
   an `iterable` object producing key-value pairs).
   All such keys must be strings.

   The type is roughly equivalent to the following code:

```python
class SimpleNamespace:
    def __init__(self, mapping_or_iterable=(), /, **kwargs):
        self.__dict__.update(mapping_or_iterable)
        self.__dict__.update(kwargs)

    def __repr__(self):
        items = (f"{k}={v!r}" for k, v in self.__dict__.items())
        return "{}({})".format(type(self).__name__, ", ".join(items))

    def __eq__(self, other):
        if isinstance(self, SimpleNamespace) and isinstance(other, SimpleNamespace):
           return self.__dict__ == other.__dict__
        return NotImplemented
```

   `SimpleNamespace` may be useful as a replacement for `class NS: pass`.
   However, for a structured record type use `collections.namedtuple`
   instead.

   `SimpleNamespace` objects are supported by `copy.replace`.

   New in version 3.3

   Changed in version 3.9
      Attribute order in the repr changed from alphabetical to insertion (like
      `dict`).

   Changed in version 3.13
      Added support for an optional positional argument.

**`DynamicClassAttribute(fget=None, fset=None, fdel=None, doc=None)`**

   Route attribute access on a class to `object.__getattr__`.

   This is a descriptor, used to define attributes that act differently when
   accessed through an instance and through a class.  Instance access remains
   normal, but access to an attribute through a class will be routed to the
   class's `__getattr__` method; this is done by raising `AttributeError`.

   This allows one to have properties active on an instance, and have virtual
   attributes on the class with the same name (see `enum.Enum` for an example).

   New in version 3.4

---
Source: Python documentation, https://docs.python.org/3/library/types.html. Licence: PSF License 2, examples 0BSD.
