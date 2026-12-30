# Expressions: Binary bitwise operations

Each of the three bitwise operations has a different priority level:

```python
and_expr: `shift_expr` | `and_expr` "&" `shift_expr`
xor_expr: `and_expr` | `xor_expr` "^" `and_expr`
or_expr: `xor_expr` | `or_expr` "|" `xor_expr`
```

The `&` operator yields the bitwise AND of its arguments, which must be
integers or one of them must be a custom object overriding `object.__and__` or
`object.__rand__` special methods.

The `^` operator yields the bitwise XOR (exclusive OR) of its arguments, which
must be integers or one of them must be a custom object overriding `object.__xor__` or
`object.__rxor__` special methods.

The `|` operator yields the bitwise (inclusive) OR of its arguments, which
must be integers or one of them must be a custom object overriding `object.__or__` or
`object.__ror__` special methods.

---
Source: Python documentation, https://docs.python.org/3/reference/expressions.html. Licence: PSF License 2, examples 0BSD.
