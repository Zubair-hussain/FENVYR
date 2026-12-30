# Enum guide: How are Enums and Flags different?

Enums have a custom metaclass that affects many aspects of both derived `Enum`
classes and their instances (members).

### Enum Classes

The `EnumType` metaclass is responsible for providing the
`object.__contains__`, `object.__dir__`, `object.__iter__` and other methods that
allow one to do things with an `Enum` class that fail on a typical
class, such as `list(Color)` or `some_enum_var in Color`.  `EnumType` is
responsible for ensuring that various other methods on the final `Enum`
class are correct (such as `object.__new__`, `object.__getnewargs__`,
`object.__str__` and `object.__repr__`).

### Flag Classes

Flags have an expanded view of aliasing: to be canonical, the value of a flag
needs to be a power-of-two value, and not a duplicate name.  So, in addition to the
`Enum` definition of alias, a flag with no value (a.k.a. `0`) or with more than one
power-of-two value (e.g. `3`) is considered an alias.

### Enum Members (aka instances)

The most interesting thing about enum members is that they are singletons.
`EnumType` creates them all while it is creating the enum class itself,
and then puts a custom `object.__new__` in place to ensure that no new ones are
ever instantiated by returning only the existing member instances.

### Flag Members

Flag members can be iterated over just like the `Flag` class, and only the
canonical members will be returned.  For example:

```python
>>> list(Color)
[<Color.RED: 1>, <Color.GREEN: 2>, <Color.BLUE: 4>]
```

(Note that `BLACK`, `PURPLE`, and `WHITE` do not show up.)

Inverting a flag member returns the corresponding positive value,
rather than a negative value --- for example:

```python
>>> ~Color.RED
<Color.GREEN|BLUE: 6>
```

Flag members have a length corresponding to the number of power-of-two values
they contain.  For example:

```python
>>> len(Color.PURPLE)
2
```

---
Source: Python documentation, https://docs.python.org/3/howto/enum.html. Licence: PSF License 2, examples 0BSD.
