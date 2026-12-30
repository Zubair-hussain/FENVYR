# Expressions: Expression lists

```python
starred_expression: "*" `or_expr` | `expression`
flexible_expression: `assignment_expression` | `starred_expression`
flexible_expression_list: `flexible_expression` ("," `flexible_expression`)* [","]
starred_expression_list: `starred_expression` ("," `starred_expression`)* [","]
expression_list: `expression` ("," `expression`)* [","]
```

Except when part of a list or set display, an expression list
containing at least one comma yields a tuple.  The length of
the tuple is the number of expressions in the list.  The expressions are
evaluated from left to right.

A trailing comma is required only to create a one-item tuple,
such as `1,`; it is optional in all other cases.
A single expression without a
trailing comma doesn't create a tuple, but rather yields the value of that
expression. (To create an empty tuple, use an empty pair of parentheses:
`()`.)

### Iterable unpacking

In an expression list or tuple, list or set display, any expression
may be prefixed with an asterisk (`*`).
This denotes `iterable unpacking`.

At runtime, the asterisk-prefixed expression must evaluate
to an `iterable`.
The iterable is expanded into a sequence of items,
which are included in the new tuple, list, or set, at the site of
the unpacking.

New in version 3.5
   Iterable unpacking in expression lists, originally proposed by `448`.

New in version 3.11
   Any item in an expression list may be starred. See `646`.

---
Source: Python documentation, https://docs.python.org/3/reference/expressions.html. Licence: PSF License 2, examples 0BSD.
