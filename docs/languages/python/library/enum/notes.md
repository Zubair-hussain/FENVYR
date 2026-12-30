# enum --- Support for enumerations: Notes

`IntEnum`, `StrEnum`, and `IntFlag`

   These three enum types are designed to be drop-in replacements for existing
   integer- and string-based values; as such, they have extra limitations:

   - `__str__` uses the value and not the name of the enum member

   - `__format__`, because it uses `__str__`, will also use the value of
     the enum member instead of its name

   If you do not need/want those limitations, you can either create your own
   base class by mixing in the `int` or `str` type yourself:

```python
>>> from enum import Enum
>>> class MyIntEnum(int, Enum):
...     pass
```

   or you can reassign the appropriate `str`, etc., in your enum:

```python
>>> from enum import Enum, IntEnum
>>> class MyIntEnum(IntEnum):
...     __str__ = Enum.__str__
```

---
Source: Python documentation, https://docs.python.org/3/library/enum.html. Licence: PSF License 2, examples 0BSD.
