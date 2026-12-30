# enum --- Support for enumerations: Utilities and decorators

**`auto`**

   *auto* can be used in place of a value.  If used, the *Enum* machinery will
   call an `Enum`'s `Enum._generate_next_value_` to get an appropriate value.
   For `Enum` and `IntEnum` that appropriate value will be the highest value seen
   plus one; for `Flag` and `IntFlag` it will be the first power-of-two greater
   than the highest value seen; for `StrEnum` it will be the lower-cased version of
   the member's name.  Care must be taken if mixing *auto()* with manually
   specified values.

   *auto* instances are only resolved when at the top level of an assignment, either by
   itself or as part of a tuple:

   * `FIRST = auto()` will work (auto() is replaced with `1`);
   * `SECOND = auto(), -2` will work (auto is replaced with `2`, so `2, -2` is
     used to create the `SECOND` enum member;
   * `THIRD = [auto(), -3]` will *not* work (`[<auto instance>, -3]` is used to
     create the `THIRD` enum member)

   Changed in version 3.11.1

      In prior versions, `auto()` had to be the only thing
      on the assignment line to work properly.

   `_generate_next_value_` can be overridden to customize the values used by
   *auto*.

   **Note:** In version 3.13 the default `_generate_next_value_` will always return
             the highest member value incremented by 1, and will fail if any
             member is an incompatible type.

**`property`**

   A decorator similar to the built-in `property`, but specifically for
   enumerations.  It allows member attributes to have the same names as members
   themselves.

   **Note:** The *property* and the member must be defined in separate classes;
             for example, the *value* and *name* attributes are defined in the
             *Enum* class, and *Enum* subclasses can define members with the
             names `value` and `name`.

   New in version 3.11

**`unique`**

   A `class` decorator specifically for enumerations.  It searches an
   enumeration's `EnumType.__members__`, gathering any aliases it finds; if any are
   found `ValueError` is raised with the details:

```python
>>> from enum import Enum, unique
>>> @unique
... class Mistake(Enum):
...     ONE = 1
...     TWO = 2
...     THREE = 3
...     FOUR = 3
...
Traceback (most recent call last):
...
ValueError: duplicate values found in <enum 'Mistake'>: FOUR -> THREE
```

**`verify`**

   A `class` decorator specifically for enumerations.  Members from
   `EnumCheck` are used to specify which constraints should be checked
   on the decorated enumeration.

   New in version 3.11

**`member`**

   A decorator for use in enums: its target will become a member.

   New in version 3.11

**`nonmember`**

   A decorator for use in enums: its target will not become a member.

   New in version 3.11

**`global_enum`**

   A decorator to change the `str()` and `repr` of an enum
   to show its members as belonging to the module instead of its class.
   Should only be used when the enum members are exported
   to the module global namespace (see `re.RegexFlag` for an example).

   New in version 3.11

**`show_flag_values(value)`**

   Return a list of all power-of-two integers contained in a flag *value*.

   New in version 3.11

**`bin(num, max_bits=None)`**

   Like built-in `bin`, except negative values are represented in
   two's complement, and the leading bit always indicates sign
   (`0` implies positive, `1` implies negative).

      >>> import enum
      >>> enum.bin(10)
      '0b0 1010'
      >>> enum.bin(~10)   # ~10 is -11
      '0b1 0101'

   New in version 3.11

---------------

---
Source: Python documentation, https://docs.python.org/3/library/enum.html. Licence: PSF License 2, examples 0BSD.
