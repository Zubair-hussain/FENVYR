# Built-in Types: Boolean Type - bool

Booleans represent truth values. The `bool` type has exactly two
constant instances: `True` and `False`.

The built-in function `bool`  converts any value to a boolean, if the
value can be interpreted as a truth value (see section `truth` above).

For logical operations, use the `boolean operators` `and`,
`or` and `not`.
When applying the bitwise operators `&`, `|`, `^` to two booleans, they
return a bool equivalent to the logical operations "and", "or", "xor". However,
the logical operators `and`, `or` and `!=` should be preferred
over `&`, `|` and `^`.

Deprecated since version 3.12

   The use of the bitwise inversion operator `~` is deprecated and will
   raise an error in Python 3.16.

`bool` is a subclass of `int` (see `typesnumeric`). In
many numeric contexts, `False` and `True` behave like the integers 0 and 1, respectively.
However, relying on this is discouraged; explicitly convert using `int`
instead.

---
Source: Python documentation, https://docs.python.org/3/builtins/stdtypes.html. Licence: PSF License 2, examples 0BSD.
