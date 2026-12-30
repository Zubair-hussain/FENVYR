# Simple statements

A simple statement is comprised within a single logical line. Several simple
statements may occur on a single line separated by semicolons.  The syntax for
simple statements is:

```python
simple_stmt: `expression_stmt`
           : | `assert_stmt`
           : | `assignment_stmt`
           : | `augmented_assignment_stmt`
           : | `annotated_assignment_stmt`
           : | `pass_stmt`
           : | `del_stmt`
           : | `return_stmt`
           : | `raise_stmt`
           : | `break_stmt`
           : | `continue_stmt`
           : | `import_stmt`
           : | `future_stmt`
           : | `global_stmt`
           : | `nonlocal_stmt`
           : | `type_stmt`
```

---
Source: Python documentation, https://docs.python.org/3/reference/simple_stmts.html. Licence: PSF License 2, examples 0BSD.
