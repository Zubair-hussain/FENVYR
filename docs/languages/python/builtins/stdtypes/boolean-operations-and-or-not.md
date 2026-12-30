# Built-in Types: Boolean Operations --- and, or, not

These are the Boolean operations, ordered by ascending priority:

+-------------+---------------------------------+-------+
| Operation   | Result                          | Notes |
+=============+=================================+=======+
| `x or y`  | if *x* is true, then *x*, else  | \(1)  |
|             | *y*                             |       |
+-------------+---------------------------------+-------+
| `x and y` | if *x* is false, then *x*, else | \(2)  |
|             | *y*                             |       |
+-------------+---------------------------------+-------+
| `not x`   | if *x* is false, then `True`, | \(3)  |
|             | else `False`                  |       |
+-------------+---------------------------------+-------+

Notes:

(1)
   This is a short-circuit operator, so it only evaluates the second
   argument if the first one is false.

(2)
   This is a short-circuit operator, so it only evaluates the second
   argument if the first one is true.

(3)
   `not` has a lower priority than non-Boolean operators, so `not a == b` is
   interpreted as `not (a == b)`, and `a == not b` is a syntax error.

---
Source: Python documentation, https://docs.python.org/3/builtins/stdtypes.html. Licence: PSF License 2, examples 0BSD.
