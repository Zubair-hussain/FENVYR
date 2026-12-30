# Enum guide: Derived Enumerations

### IntEnum

The first variation of `Enum` that is provided is also a subclass of
`int`.  Members of an `IntEnum` can be compared to integers;
by extension, integer enumerations of different types can also be compared
to each other:

```python
>>> from enum import IntEnum
>>> class Shape(IntEnum):
...     CIRCLE = 1
...     SQUARE = 2
...
>>> class Request(IntEnum):
...     POST = 1
...     GET = 2
...
>>> Shape == 1
False
>>> Shape.CIRCLE == 1
True
>>> Shape.CIRCLE == Request.POST
True
```

However, they still can't be compared to standard `Enum` enumerations:

```python
>>> class Shape(IntEnum):
...     CIRCLE = 1
...     SQUARE = 2
...
>>> class Color(Enum):
...     RED = 1
...     GREEN = 2
...
>>> Shape.CIRCLE == Color.RED
False
```

`IntEnum` values behave like integers in other ways you'd expect:

```python
>>> int(Shape.CIRCLE)
1
>>> ['a', 'b', 'c'][Shape.CIRCLE]
'b'
>>> [i for i in range(Shape.SQUARE)]
[0, 1]
```

### StrEnum

The second variation of `Enum` that is provided is also a subclass of
`str`.  Members of a `StrEnum` can be compared to strings;
by extension, string enumerations of different types can also be compared
to each other.

New in version 3.11

### IntFlag

The next variation of `Enum` provided, `IntFlag`, is also based
on `int`.  The difference being `IntFlag` members can be combined
using the bitwise operators (&, \|, ^, ~) and the result is still an
`IntFlag` member, if possible.  Like `IntEnum`, `IntFlag`
members are also integers and can be used wherever an `int` is used.

**Note:**

    Any operation on an `IntFlag` member besides the bit-wise operations will
    lose the `IntFlag` membership.

    Bit-wise operations that result in invalid `IntFlag` values will lose the
    `IntFlag` membership.  See `FlagBoundary` for
    details.

New in version 3.6
Changed in version 3.11

Sample `IntFlag` class:

```python
>>> from enum import IntFlag
>>> class Perm(IntFlag):
...     R = 4
...     W = 2
...     X = 1
...
>>> Perm.R | Perm.W
<Perm.R|W: 6>
>>> Perm.R + Perm.W
6
>>> RW = Perm.R | Perm.W
>>> Perm.R in RW
True
```

It is also possible to name the combinations:

```python
>>> class Perm(IntFlag):
...     R = 4
...     W = 2
...     X = 1
...     RWX = 7
...
>>> Perm.RWX
<Perm.RWX: 7>
>>> ~Perm.RWX
<Perm: 0>
>>> Perm(7)
<Perm.RWX: 7>
```

**Note:**

    Named combinations are considered aliases.  Aliases do not show up during
    iteration, but can be returned from by-value lookups.

Changed in version 3.11

Another important difference between `IntFlag` and `Enum` is that
if no flags are set (the value is 0), its boolean evaluation is `False`:

```python
>>> Perm.R & Perm.X
<Perm: 0>
>>> bool(Perm.R & Perm.X)
False
```

Because `IntFlag` members are also subclasses of `int` they can
be combined with them (but may lose `IntFlag` membership:

```python
>>> Perm.X | 4
<Perm.R|X: 5>

>>> Perm.X + 8
9
```

**Note:**

    The negation operator, `~`, always returns an `IntFlag` member with a
    positive value:

```python
>>> (~Perm.X).value == (Perm.R|Perm.W).value == 6
True
```

`IntFlag` members can also be iterated over:

```python
>>> list(RW)
[<Perm.R: 4>, <Perm.W: 2>]
```

New in version 3.11

### Flag

The last variation is `Flag`.  Like `IntFlag`, `Flag`
members can be combined using the bitwise operators (&, \|, ^, ~).  Unlike
`IntFlag`, they cannot be combined with, nor compared against, any
other `Flag` enumeration, nor `int`.  While it is possible to
specify the values directly it is recommended to use `auto` as the
value and let `Flag` select an appropriate value.

New in version 3.6

Like `IntFlag`, if a combination of `Flag` members results in no
flags being set, the boolean evaluation is `False`:

```python
>>> from enum import Flag, auto
>>> class Color(Flag):
...     RED = auto()
...     BLUE = auto()
...     GREEN = auto()
...
>>> Color.RED & Color.GREEN
<Color: 0>
>>> bool(Color.RED & Color.GREEN)
False
```

Individual flags should have values that are powers of two (1, 2, 4, 8, ...),
while combinations of flags will not:

```python
>>> class Color(Flag):
...     RED = auto()
...     BLUE = auto()
...     GREEN = auto()
...     WHITE = RED | BLUE | GREEN
...
>>> Color.WHITE
<Color.WHITE: 7>
```

Giving a name to the "no flags set" condition does not change its boolean
value:

```python
>>> class Color(Flag):
...     BLACK = 0
...     RED = auto()
...     BLUE = auto()
...     GREEN = auto()
...
>>> Color.BLACK
<Color.BLACK: 0>
>>> bool(Color.BLACK)
False
```

`Flag` members can also be iterated over:

```python
>>> purple = Color.RED | Color.BLUE
>>> list(purple)
[<Color.RED: 1>, <Color.BLUE: 2>]
```

New in version 3.11

**Note:**

    For the majority of new code, `Enum` and `Flag` are strongly
    recommended, since `IntEnum` and `IntFlag` break some
    semantic promises of an enumeration (by being comparable to integers, and
    thus by transitivity to other unrelated enumerations).  `IntEnum`
    and `IntFlag` should be used only in cases where `Enum` and
    `Flag` will not do; for example, when integer constants are replaced
    with enumerations, or for interoperability with other systems.

### Others

While `IntEnum` is part of the `enum` module, it would be very
simple to implement independently:

```python
class IntEnum(int, ReprEnum):   # or Enum instead of ReprEnum
    pass
```

This demonstrates how similar derived enumerations can be defined; for example
a `FloatEnum` that mixes in `float` instead of `int`.

Some rules:

1. When subclassing `Enum`, mix-in types must appear before the
   `Enum` class itself in the sequence of bases, as in the `IntEnum`
   example above.
2. Mix-in types must be subclassable. For example, `bool` and
   `range` are not subclassable and will throw an error during Enum
   creation if used as the mix-in type.
3. While `Enum` can have members of any type, once you mix in an
   additional type, all the members must have values of that type, e.g.
   `int` above.  This restriction does not apply to mix-ins which only
   add methods and don't specify another type.
4. When another data type is mixed in, the `Enum.value` attribute is *not the
   same* as the enum member itself, although it is equivalent and will compare
   equal.
5. A `data type` is a mixin that defines `object.__new__`, or a
   `dataclasses.dataclass`
6. %-style formatting:  `%s` and `%r` call the `Enum` class's
   `object.__str__` and `object.__repr__` respectively; other codes (such as
   `%i` or `%x` for IntEnum) treat the enum member as its mixed-in type.
7. `Formatted string literals`, `str.format`,
   and `format` will use the enum's `object.__str__` method.

**Note:**

   Because `IntEnum`, `IntFlag`, and `StrEnum` are
   designed to be drop-in replacements for existing constants, their
   `object.__str__` method has been reset to their data types'
   `object.__str__` method.

---
Source: Python documentation, https://docs.python.org/3/howto/enum.html. Licence: PSF License 2, examples 0BSD.
