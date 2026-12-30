# Simple statements: The continue statement

```python
continue_stmt: "continue"
```

`continue` may only occur syntactically nested in a `for` or
`while` loop, but not nested in a function or class definition within
that loop.  It continues with the next cycle of the nearest enclosing loop.

When `continue` passes control out of a `try` statement with a
`finally` clause, that `finally` clause is executed before
really starting the next loop cycle.

---
Source: Python documentation, https://docs.python.org/3/reference/simple_stmts.html. Licence: PSF License 2, examples 0BSD.
