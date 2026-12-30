# Expressions: Unary arithmetic and bitwise operations

All unary arithmetic and bitwise operations have the same priority:

```python
u_expr: `power` | "-" `u_expr` | "+" `u_expr` | "~" `u_expr`
```

The unary `-` (minus) operator yields the negation of its numeric argument; the
operation can be overridden with the `object.__neg__` special method.

The unary `+` (plus) operator yields its numeric argument unchanged; the
operation can be overridden with the `object.__pos__` special method.

The unary `~` (invert) operator yields the bitwise inversion of its integer
argument.  The bitwise inversion of `x` is defined as `-(x+1)`.  It only
applies to integral numbers or to custom objects that override the
`object.__invert__` special method.

In all three cases, if the argument does not have the proper type, a
`TypeError` exception is raised.

---
Source: Python documentation, https://docs.python.org/3/reference/expressions.html. Licence: PSF License 2, examples 0BSD.
