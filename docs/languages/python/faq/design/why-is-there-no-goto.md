# Design and History FAQ: Why is there no goto?

In the 1970s people realized that unrestricted goto could lead
to messy "spaghetti" code that was hard to understand and revise.
In a high-level language, it is also unneeded as long as there
are ways to branch (in Python, with `if` statements and `or`,
`and`, and `if`/`else` expressions) and loop (with `while`
and `for` statements, possibly containing `continue` and `break`).

One can also use exceptions to provide a "structured goto"
that works even across
function calls.  Many feel that exceptions can conveniently emulate all
reasonable uses of the `go` or `goto` constructs of C, Fortran, and other
languages.  For example:

```python
class label(Exception): pass  # declare a label

try:
    ...
    if condition: raise label()  # goto label
    ...
except label:  # where to goto
    pass
...
```

This doesn't allow you to jump into the middle of a loop, but that's usually
considered an abuse of `goto` anyway.  Use sparingly.

---
Source: Python documentation, https://docs.python.org/3/faq/design.html. Licence: PSF License 2, examples 0BSD.
