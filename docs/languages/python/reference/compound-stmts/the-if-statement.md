# Compound statements: The if statement

The `if` statement is used for conditional execution:

```python
if_stmt: "if" `assignment_expression` ":" `suite`
       : ("elif" `assignment_expression` ":" `suite`)*
       : ["else" ":" `suite`]
```

It selects exactly one of the suites by evaluating the expressions one by one
until one is found to be true (see section `booleans` for the definition of
true and false); then that suite is executed (and no other part of the
`if` statement is executed or evaluated).  If all expressions are
false, the suite of the `else` clause, if present, is executed.

---
Source: Python documentation, https://docs.python.org/3/reference/compound_stmts.html. Licence: PSF License 2, examples 0BSD.
