# Enum guide: Finer Points

### Supported `__dunder__` and `_sunder_` names

The supported `__dunder__` and `_sunder_` names can be found in the `Enum API documentation`.

### _Private__names

`Private names` are not converted to enum members,
but remain normal attributes.

Changed in version 3.11

### `Enum` member type

Enum members are instances of their enum class, and are normally accessed as
`EnumClass.member`.  In certain situations, such as writing custom enum
behavior, being able to access one member directly from another is useful,
and is supported; however, in order to avoid name clashes between member names
and attributes/methods from mixed-in classes, upper-case names are strongly
recommended.

Changed in version 3.5

### Creating members that are mixed with other data types

When subclassing other data types, such as `int` or `str`, with
an `Enum`, all values after the `=` are passed to that data type's
constructor.  For example:

```python
>>> class MyEnum(IntEnum):      # help(int) -> int(x, base=10) -> integer
...     example = '11', 16      # so x='11' and base=16
...
>>> MyEnum.example.value        # and hex(11) is...
17
```

### Boolean value of `Enum` classes and members

Enum classes that are mixed with non-`Enum` types (such as
`int`, `str`, etc.) are evaluated according to the mixed-in
type's rules; otherwise, all members evaluate as `True`.  To make your
own enum's boolean evaluation depend on the member's value add the following to
your class:

```python
def __bool__(self):
    return bool(self.value)
```

Plain `Enum` classes always evaluate as `True`.

### `Enum` classes with methods

If you give your enum subclass extra methods, like the Planet
class below, those methods will show up in a `dir` of the member,
but not of the class:

```python
>>> dir(Planet)                         # doctest: +SKIP
['EARTH', 'JUPITER', 'MARS', 'MERCURY', 'NEPTUNE', 'SATURN', 'URANUS', 'VENUS', '__class__', '__doc__', '__members__', '__module__']
>>> dir(Planet.EARTH)                   # doctest: +SKIP
['__class__', '__doc__', '__module__', 'mass', 'name', 'radius', 'surface_gravity', 'value']
```

### Combining members of `Flag`

Iterating over a combination of `Flag` members will only return the members that
are comprised of a single bit:

```python
>>> class Color(Flag):
...     RED = auto()
...     GREEN = auto()
...     BLUE = auto()
...     MAGENTA = RED | BLUE
...     YELLOW = RED | GREEN
...     CYAN = GREEN | BLUE
...
>>> Color(3)  # named combination
<Color.YELLOW: 3>
>>> Color(7)      # not named combination
<Color.RED|GREEN|BLUE: 7>
```

### `Flag` and `IntFlag` minutia

Using the following snippet for our examples:

```python
>>> class Color(IntFlag):
...     BLACK = 0
...     RED = 1
...     GREEN = 2
...     BLUE = 4
...     PURPLE = RED | BLUE
...     WHITE = RED | GREEN | BLUE
...
```

the following are true:

- single-bit flags are canonical
- multi-bit and zero-bit flags are aliases
- only canonical flags are returned during iteration:

```python
>>> list(Color.WHITE)
[<Color.RED: 1>, <Color.GREEN: 2>, <Color.BLUE: 4>]
```

- negating a flag or flag set returns a new flag/flag set with the
  corresponding positive integer value:

```python
>>> Color.BLUE
<Color.BLUE: 4>

>>> ~Color.BLUE
<Color.RED|GREEN: 3>
```

- names of pseudo-flags are constructed from their members' names:

```python
>>> (Color.RED | Color.GREEN).name
'RED|GREEN'

>>> class Perm(IntFlag):
...     R = 4
...     W = 2
...     X = 1
...
>>> (Perm.R & Perm.W).name is None  # effectively Perm(0)
True
```

- multi-bit flags, aka aliases, can be returned from operations:

```python
>>> Color.RED | Color.BLUE
<Color.PURPLE: 5>

>>> Color(7)  # or Color(-1)
<Color.WHITE: 7>

>>> Color(0)
<Color.BLACK: 0>
```

- membership / containment checking: zero-valued flags are always considered
  to be contained:

```python
>>> Color.BLACK in Color.WHITE
True
```

  otherwise, only if all bits of one flag are in the other flag will True
  be returned:

```python
>>> Color.PURPLE in Color.WHITE
True

>>> Color.GREEN in Color.PURPLE
False
```

There is a new boundary mechanism that controls how out-of-range / invalid
bits are handled: `STRICT`, `CONFORM`, `EJECT`, and `KEEP`:

* STRICT --> raises an exception when presented with invalid values
* CONFORM --> discards any invalid bits
* EJECT --> lose Flag status and become a normal int with the given value
* KEEP --> keep the extra bits

  - keeps Flag status and extra bits
  - extra bits do not show up in iteration
  - extra bits do show up in repr() and str()

The default for Flag is `STRICT`, the default for `IntFlag` is `EJECT`,
and the default for `_convert_` is `KEEP` (see `ssl.Options` for an
example of when `KEEP` is needed).

---
Source: Python documentation, https://docs.python.org/3/howto/enum.html. Licence: PSF License 2, examples 0BSD.
