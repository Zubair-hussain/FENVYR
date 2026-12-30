# Expressions: Shifting operations

The shifting operations have lower priority than the arithmetic operations:

```python
shift_expr: `a_expr` | `shift_expr` ("<<" | ">>") `a_expr`
```

These operators accept integers as arguments.  They shift the first argument to
the left or right by the number of bits given by the second argument.

The left shift operation can be customized using the special `object.__lshift__`
and `object.__rlshift__` methods.
The right shift operation can be customized using the special `object.__rshift__`
and `object.__rrshift__` methods.

A right shift by *n* bits is defined as floor division by `pow(2,n)`.  A left
shift by *n* bits is defined as multiplication with `pow(2,n)`.

---
Source: Python documentation, https://docs.python.org/3/reference/expressions.html. Licence: PSF License 2, examples 0BSD.
