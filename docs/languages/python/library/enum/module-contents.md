# enum --- Support for enumerations: Module contents

`EnumType`

      The `type` for Enum and its subclasses.

   `Enum`

      Base class for creating enumerated constants.

   `IntEnum`

      Base class for creating enumerated constants that are also
      subclasses of `int`. (Notes)

   `StrEnum`

      Base class for creating enumerated constants that are also
      subclasses of `str`. (Notes)

   `Flag`

      Base class for creating enumerated constants that can be combined using
      the bitwise operations without losing their `Flag` membership.

   `IntFlag`

      Base class for creating enumerated constants that can be combined using
      the bitwise operators without losing their `IntFlag` membership.
      `IntFlag` members are also subclasses of `int`. (Notes)

   `ReprEnum`

      Used by `IntEnum`, `StrEnum`, and `IntFlag`
      to keep the `str()` of the mixed-in type.

   `EnumCheck`

      An enumeration with the values `CONTINUOUS`, `NAMED_FLAGS`, and
      `UNIQUE`, for use with `verify` to ensure various constraints
      are met by a given enumeration.

   `FlagBoundary`

      An enumeration with the values `STRICT`, `CONFORM`, `EJECT`, and
      `KEEP` which allows for more fine-grained control over how invalid values
      are dealt with in an enumeration.

   `EnumDict`

      A subclass of `dict` for use when subclassing `EnumType`.

   `auto`

      Instances are replaced with an appropriate value for Enum members.
      `StrEnum` defaults to the lower-cased version of the member name,
      while other Enums default to 1 and increase from there.

   `enum.property`

      Allows `Enum` members to have attributes without conflicting with
      member names.  The `value` and `name` attributes are implemented this
      way.

   `unique`

      Enum class decorator that ensures only one name is bound to any one value.

   `verify`

      Enum class decorator that checks user-selectable constraints on an
      enumeration.

   `member`

      Make `obj` a member.  Can be used as a decorator.

   `nonmember`

      Do not make `obj` a member.  Can be used as a decorator.

   `global_enum`

      Modify the `str()` and `repr` of an enum
      to show its members as belonging to the module instead of its class,
      and export the enum members to the global namespace.

   `show_flag_values`

      Return a list of all power-of-two integers contained in a flag.

   `enum.bin`

      Like built-in `bin`, except negative values are represented in
      two's complement, and the leading bit always indicates sign
      (`0` implies positive, `1` implies negative).

New in version 3.6  `Flag`, `IntFlag`, `auto`
New in version 3.11  `StrEnum`, `EnumCheck`, `ReprEnum`, `FlagBoundary`, `property`, `member`, `nonmember`, `global_enum`, `show_flag_values`
New in version 3.13  `EnumDict`

---------------

---
Source: Python documentation, https://docs.python.org/3/library/enum.html. Licence: PSF License 2, examples 0BSD.
