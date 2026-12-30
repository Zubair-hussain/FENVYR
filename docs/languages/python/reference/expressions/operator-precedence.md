# Expressions: Operator precedence

The following table summarizes the operator precedence in Python, from highest
precedence (most binding) to lowest precedence (least binding).  Operators in
the same box have the same precedence.  Unless the syntax is explicitly given,
operators are binary.  Operators in the same box group left to right (except for
exponentiation and conditional expressions, which group from right to left).

Note that comparisons, membership tests, and identity tests, all have the same
precedence and have a left-to-right chaining feature as described in the
`comparisons` section.

+-----------------------------------------------+-------------------------------------+
| Operator                                      | Description                         |
+===============================================+=====================================+
| `(expressions...)`,                         | Binding or parenthesized            |
|                                               | expression,                         |
| `[expressions...]`,                         | list display,                       |
| `{key: value...}`,                          | dictionary display,                 |
| `{expressions...}`                          | set display                         |
+-----------------------------------------------+-------------------------------------+
| `x[index]`, `x[index:index]`              | Subscription (including slicing),   |
| `x(arguments...)`, `x.attribute`          | call, attribute reference           |
+-----------------------------------------------+-------------------------------------+
| `await x`                    | Await expression                    |
+-----------------------------------------------+-------------------------------------+
| `**`                                        | Exponentiation [#]_                 |
+-----------------------------------------------+-------------------------------------+
| `+x`, `-x`, `~x`                        | Positive, negative, bitwise NOT     |
+-----------------------------------------------+-------------------------------------+
| `*`, `@`, `/`, `//`, `%`            | Multiplication, matrix              |
|                                               | multiplication, division, floor     |
|                                               | division, remainder [#]_            |
+-----------------------------------------------+-------------------------------------+
| `+`, `-`                                  | Addition and subtraction            |
+-----------------------------------------------+-------------------------------------+
| `<<`, `>>`                                | Shifts                              |
+-----------------------------------------------+-------------------------------------+
| `&`                                         | Bitwise AND                         |
+-----------------------------------------------+-------------------------------------+
| `^`                                         | Bitwise XOR                         |
+-----------------------------------------------+-------------------------------------+
| `|`                                         | Bitwise OR                          |
+-----------------------------------------------+-------------------------------------+
| `in`, `not in`,             | Comparisons, including membership   |
| `is`, `is not`, `<`,      | tests and identity tests            |
| `<=`, `>`, `>=`, `!=`, `==`         |                                     |
+-----------------------------------------------+-------------------------------------+
| `not x`                        | Boolean NOT                         |
+-----------------------------------------------+-------------------------------------+
| `and`                                | Boolean AND                         |
+-----------------------------------------------+-------------------------------------+
| `or`                                 | Boolean OR                          |
+-----------------------------------------------+-------------------------------------+
| `??`                                 | Boolean COALESCE                    |
+-----------------------------------------------+-------------------------------------+
| `if` -- `else`   | Conditional expression              |
+-----------------------------------------------+-------------------------------------+
| `lambda`                             | Lambda expression                   |
+-----------------------------------------------+-------------------------------------+
| `:=`                                        | Assignment expression               |
+-----------------------------------------------+-------------------------------------+

   The comparison operators on strings compare at the level of Unicode code
   points. This may be counter-intuitive to humans.  For example,
   `"\u00C7" == "\u0043\u0327"` is `False`, even though both strings
   represent the same abstract character "LATIN CAPITAL LETTER C WITH CEDILLA".

   To compare strings at the level of abstract characters (that is, in a way
   intuitive to humans), use `unicodedata.normalize`.

---
Source: Python documentation, https://docs.python.org/3/reference/expressions.html. Licence: PSF License 2, examples 0BSD.
