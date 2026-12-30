# reprlib --- Alternate repr implementation: Repr Objects

`Repr` instances provide several attributes which can be used to provide
size limits for the representations of different object types,  and methods
which format specific object types.

**`Repr.fillvalue`**

   This string is displayed for recursive references. It defaults to
   `...`.

   New in version 3.11

**`Repr.maxlevel`**

   Depth limit on the creation of recursive representations.  The default is `6`.

**`Repr.maxdict`**

               Repr.maxlist
               Repr.maxtuple
               Repr.maxset
               Repr.maxfrozenset
               Repr.maxdeque
               Repr.maxarray

   Limits on the number of entries represented for the named object type.  The
   default is `4` for `maxdict`, `5` for `maxarray`, and  `6` for
   the others.

**`Repr.maxlong`**

   Maximum number of characters in the representation for an integer.  Digits
   are dropped from the middle.  The default is `40`.

**`Repr.maxstring`**

   Limit on the number of characters in the representation of the string.  Note
   that the "normal" representation of the string is used as the character source:
   if escape sequences are needed in the representation, these may be mangled when
   the representation is shortened.  The default is `30`.

**`Repr.maxother`**

   This limit is used to control the size of object types for which no specific
   formatting method is available on the `Repr` object. It is applied in a
   similar manner as `maxstring`.  The default is `20`.

**`Repr.indent`**

   If this attribute is set to `None` (the default), the output is formatted
   with no line breaks or indentation, like the standard `repr`.
   For example:

```indent
>>> example = [
...     1, 'spam', {'a': 2, 'b': 'spam eggs', 'c': {3: 4.5, 6: []}}, 'ham']
>>> import reprlib
>>> aRepr = reprlib.Repr()
>>> print(aRepr.repr(example))
[1, 'spam', {'a': 2, 'b': 'spam eggs', 'c': {3: 4.5, 6: []}}, 'ham']
```

   If `Repr.indent` is set to a string, each recursion level
   is placed on its own line, indented by that string:

```indent
>>> aRepr.indent = '-->'
>>> print(aRepr.repr(example))
[
-->1,
-->'spam',
-->{
-->-->'a': 2,
-->-->'b': 'spam eggs',
-->-->'c': {
-->-->-->3: 4.5,
-->-->-->6: [],
-->-->},
-->},
-->'ham',
]
```

   Setting `Repr.indent` to a positive integer value behaves as if it
   was set to a string with that number of spaces:

```indent
>>> aRepr.indent = 4
>>> print(aRepr.repr(example))
[
    1,
    'spam',
    {
        'a': 2,
        'b': 'spam eggs',
        'c': {
            3: 4.5,
            6: [],
        },
    },
    'ham',
]
```

   New in version 3.12

**`Repr.repr(obj)`**

   The equivalent to the built-in `repr` that uses the formatting imposed by
   the instance.

**`Repr.repr1(obj, level)`**

   Recursive implementation used by `.repr`.  This uses the type of *obj* to
   determine which formatting method to call, passing it *obj* and *level*.  The
   type-specific methods should call `repr1` to perform recursive formatting,
   with `level - 1` for the value of *level* in the recursive  call.

**`Repr.repr_TYPE(obj, level)`**

   Formatting methods for specific types are implemented as methods with a name
   based on the type name.  In the method name, **TYPE** is replaced by
   `'_'.join(type(obj).__name__.split())`. Dispatch to these methods is
   handled by `repr1`. Type-specific methods which need to recursively
   format a value should call `self.repr1(subobj, level - 1)`.

---
Source: Python documentation, https://docs.python.org/3/library/reprlib.html. Licence: PSF License 2, examples 0BSD.
