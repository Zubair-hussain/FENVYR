# Simple statements: The pass statement

```python
pass_stmt: "pass"
```

`pass` is a null operation --- when it is executed, nothing happens.
It is useful as a placeholder when a statement is required syntactically, but no
code needs to be executed, for example:

```python
def f(arg): pass    # a function that does nothing (yet)

class C: pass       # a class with no methods (yet)
```

---
Source: Python documentation, https://docs.python.org/3/reference/simple_stmts.html. Licence: PSF License 2, examples 0BSD.
