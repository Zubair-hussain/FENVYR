# Enum guide: When to use object.__new__ vs. object.__init__

`object.__new__` must be used whenever you want to customize the actual value of
the `Enum` member.  Any other modifications may go in either
`object.__new__` or `object.__init__`, with `object.__init__` being preferred.

For example, if you want to pass several items to the constructor, but only
want one of them to be the value:

```python
>>> class Coordinate(bytes, Enum):
...     """
...     Coordinate with binary codes that can be indexed by the int code.
...     """
...     def __new__(cls, value, label, unit):
...         obj = bytes.__new__(cls, [value])
...         obj._value_ = value
...         obj.label = label
...         obj.unit = unit
...         return obj
...     PX = (0, 'P.X', 'km')
...     PY = (1, 'P.Y', 'km')
...     VX = (2, 'V.X', 'km/s')
...     VY = (3, 'V.Y', 'km/s')
...

>>> print(Coordinate['PY'])
Coordinate.PY

>>> print(Coordinate(3))
Coordinate.VY
```

**Warning:**

    *Do not* call `super().__new__()`, as the lookup-only `__new__` is the one
    that is found; instead, use the data type directly.

---
Source: Python documentation, https://docs.python.org/3/howto/enum.html. Licence: PSF License 2, examples 0BSD.
