# reprlib --- Alternate repr implementation

**`reprlib`**

**Source code:** `Lib/reprlib.py`

--------------

The `reprlib` module provides a means for producing object representations
with limits on the size of the resulting strings. This is used in the Python
debugger and may be useful in other contexts as well.

This module provides a class, an instance, and a function:

**`Repr(*, maxlevel=6, maxtuple=6, maxlist=6, maxarray=5, maxdict=4, \`**

                maxset=6, maxfrozenset=6, maxdeque=6, maxstring=30, maxlong=40, \
                maxother=30, fillvalue="...", indent=None)

   Class which provides formatting services useful in implementing functions
   similar to the built-in `repr`; size limits for  different object types
   are added to avoid the generation of representations which are excessively long.

   The keyword arguments of the constructor can be used as a shortcut to set the
   attributes of the `Repr` instance. Which means that the following
   initialization:

```python
aRepr = reprlib.Repr(maxlevel=3)
```

   Is equivalent to:

```python
aRepr = reprlib.Repr()
aRepr.maxlevel = 3
```

   See section Repr Objects for more information about `Repr`
   attributes.

   Changed in version 3.12
      Allow attributes to be set via keyword arguments.

   Changed in version 3.16
      `Repr` instances now have a string representation that includes
      their attribute values.

**`aRepr`**

   This is an instance of `Repr` which is used to provide the
   `.repr` function described below.  Changing the attributes of this
   object will affect the size limits used by `.repr` and the Python
   debugger.

**`repr(obj)`**

   This is the `Repr.repr` method of `aRepr`.  It returns a string
   similar to that returned by the built-in function of the same name, but with
   limits on most sizes.

In addition to size-limiting tools, the module also provides a decorator for
detecting recursive calls to `object.__repr__` and substituting a
placeholder string instead.

**`recursive_repr(fillvalue="...")`**

   Decorator for `object.__repr__` methods to detect recursive calls within the
   same thread.  If a recursive call is made, the *fillvalue* is returned,
   otherwise, the usual `__repr__` call is made.  For example:

```python
>>> from reprlib import recursive_repr
>>> class MyList(list):
...     @recursive_repr()
...     def __repr__(self):
...         return '<' + '|'.join(map(repr, self)) + '>'
...
>>> m = MyList('abc')
>>> m.append(m)
>>> m.append('x')
>>> print(m)
<'a'|'b'|'c'|...|'x'>
```

   New in version 3.2

---
Source: Python documentation, https://docs.python.org/3/library/reprlib.html. Licence: PSF License 2, examples 0BSD.
