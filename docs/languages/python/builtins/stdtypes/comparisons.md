# Built-in Types: Comparisons

There are eight comparison operations in Python.  They all have the same
priority (which is higher than that of the Boolean operations).  Comparisons can
be chained arbitrarily; for example, `x < y <= z` is equivalent to ``x < y and
y <= z``, except that *y* is evaluated only once (but in both cases *z* is not
evaluated at all when `x < y` is found to be false).

This table summarizes the comparison operations:

+------------+-------------------------+
| Operation  | Meaning                 |
+============+=========================+
| `<`      | strictly less than      |
+------------+-------------------------+
| `<=`     | less than or equal      |
+------------+-------------------------+
| `>`      | strictly greater than   |
+------------+-------------------------+
| `>=`     | greater than or equal   |
+------------+-------------------------+
| `==`     | equal                   |
+------------+-------------------------+
| `!=`     | not equal               |
+------------+-------------------------+
| `is`     | object identity         |
+------------+-------------------------+
| `is not` | negated object identity |
+------------+-------------------------+

Unless stated otherwise, objects of different types never compare equal.
The `==` operator is always defined but for some object types (for example,
class objects) is equivalent to `is`. The `<`, `<=`, `>` and `>=`
operators are only defined where they make sense; for example, they raise a
`TypeError` exception when one of the arguments is a complex number.

Non-identical instances of a class normally compare as non-equal unless the
class defines the `object.__eq__` method.

Instances of a class cannot be ordered with respect to other instances of the
same class, or other types of object, unless the class defines enough of the
methods `object.__lt__`, `object.__le__`, `object.__gt__`, and
`object.__ge__` (in general, `object.__lt__` and
`object.__eq__` are sufficient, if you want the conventional meanings of the
comparison operators).

The behavior of the `is` and `is not` operators cannot be
customized; also they can be applied to any two objects and never raise an
exception.

Two more operations with the same syntactic priority, `in` and
`not in`, are supported by types that are `iterable` or
implement the `object.__contains__` method.

---
Source: Python documentation, https://docs.python.org/3/builtins/stdtypes.html. Licence: PSF License 2, examples 0BSD.
