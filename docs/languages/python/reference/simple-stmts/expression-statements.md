# Simple statements: Expression statements

Expression statements are used (mostly interactively) to compute and write a
value, or (usually) to call a procedure (a function that returns no meaningful
result; in Python, procedures return the value `None`).  Other uses of
expression statements are allowed and occasionally useful.
An expression statement evaluates the expression list (which may be a single
expression).

In interactive mode, if the value is not `None`, it is converted to a string
using the built-in `repr` function and the resulting string is written to
standard output on a line by itself (except if the result is `None`, so that
procedure calls do not cause any output.)

The formal grammar for an expression statement is:

   :group: python-grammar

   expression_stmt: `starred_expression` | `yield_expression`

**Note:**

   The formal grammar for expression statements includes a special case
   for a single `yield` expression, without parentheses around it.
   This is sometimes called a `yield statement`.
   For complete documentation of `yield` semantics, see
   the `yieldexpr` section.

---
Source: Python documentation, https://docs.python.org/3/reference/simple_stmts.html. Licence: PSF License 2, examples 0BSD.
