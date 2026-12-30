# Expressions: Arithmetic conversions

When a description of an arithmetic operator below uses the phrase "the numeric
arguments are converted to a common real type", this means that the operator
implementation for built-in numeric types works as described in the
`Numeric Types` section of the standard
library documentation.

Some additional rules apply for certain operators and non-numeric operands
(for example, a string as a left argument to the `%` operator).
Extensions must define their own conversion behavior.

---
Source: Python documentation, https://docs.python.org/3/reference/expressions.html. Licence: PSF License 2, examples 0BSD.
