# Classes: Odds and Ends

Sometimes it is useful to have a data type similar to the Pascal "record" or C
"struct", bundling together a few named data items. The idiomatic approach
is to use `dataclasses` for this purpose:

```python
from dataclasses import dataclass

@dataclass
class Employee:
    name: str
    dept: str
    salary: int
```

```python
>>> john = Employee('john', 'computer lab', 1000)
>>> john.dept
'computer lab'
>>> john.salary
1000
```

A piece of Python code that expects a particular abstract data type can often be
passed a class that emulates the methods of that data type instead.  For
instance, if you have a function that formats some data from a file object, you
can define a class with methods `io.TextIOBase.read` and
`io.TextIOBase.readline` that get the
data from a string buffer instead, and pass it as an argument.

`Instance method objects` have attributes, too:
`m.__self__` is the instance
object with the method `m`, and `m.__func__` is
the `function object`
corresponding to the method.

---
Source: Python documentation, https://docs.python.org/3/tutorial/classes.html. Licence: PSF License 2, examples 0BSD.
