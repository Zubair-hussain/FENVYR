# collections.abc --- Abstract Base Classes for Containers

**`collections.abc`**

New in version 3.3
   Formerly, this module was part of the `collections` module.

**Source code:** `Lib/_collections_abc.py`

   from collections.abc import *
   import itertools
   __name__ = '<doctest>'

--------------

This module provides `abstract base classes` that
can be used to test whether a class provides a particular interface; for
example, whether it is `hashable` or whether it is a `mapping`.

An `issubclass` or `isinstance` test for an interface works in one
of three ways.

1) A newly written class can inherit directly from one of the
   abstract base classes.  The class must supply the required abstract
   methods.  The remaining mixin methods come from inheritance and can be
   overridden if desired.  Other methods may be added as needed:

```python
class C(Sequence):                      # Direct inheritance
    def __init__(self): ...             # Extra method not required by the ABC
    def __getitem__(self, index):  ...  # Required abstract method
    def __len__(self):  ...             # Required abstract method
    def count(self, value): ...         # Optionally override a mixin method
```

```python
>>> issubclass(C, Sequence)
True
>>> isinstance(C(), Sequence)
True
```

2) Existing classes and built-in classes can be registered as "virtual
   subclasses" of the ABCs.  Those classes should define the full API
   including all of the abstract methods and all of the mixin methods.
   This lets users rely on `issubclass` or `isinstance` tests
   to determine whether the full interface is supported.  The exception to
   this rule is for methods that are automatically inferred from the rest
   of the API:

```python
class D:                                 # No inheritance
    def __init__(self): ...              # Extra method not required by the ABC
    def __getitem__(self, index):  ...   # Abstract method
    def __len__(self):  ...              # Abstract method
    def count(self, value): ...          # Mixin method
    def index(self, value): ...          # Mixin method

Sequence.register(D)                     # Register instead of inherit
```

```python
>>> issubclass(D, Sequence)
True
>>> isinstance(D(), Sequence)
True
```

   In this example, class `D` does not need to define
   `__contains__`, `__iter__`, and `__reversed__` because the
   `in-operator`, the `iteration`
   logic, and the `reversed` function automatically fall back to
   using `__getitem__` and `__len__`.

3) Some simple interfaces are directly recognizable by the presence of
   the required methods (unless those methods have been set to `None`):

```python
class E:
    def __iter__(self): ...
    def __next__(self): ...
```

```python
>>> issubclass(E, Iterable)
True
>>> isinstance(E(), Iterable)
True
```

   Complex interfaces do not support this last technique because an
   interface is more than just the presence of method names.  Interfaces
   specify semantics and relationships between methods that cannot be
   inferred solely from the presence of specific method names.  For
   example, knowing that a class supplies `__getitem__`, `__len__`, and
   `__iter__` is insufficient for distinguishing a `Sequence` from
   a `Mapping`.

New in version 3.9
   These abstract classes now support `[]`. See `types-genericalias`
   and `585`.

---
Source: Python documentation, https://docs.python.org/3/library/collections.abc.html. Licence: PSF License 2, examples 0BSD.
