# annotationlib --- Functionality for introspecting annotations: Annotation semantics

The way annotations are evaluated has changed over the history of Python 3,
and currently still depends on a `future import`.
There have been execution models for annotations:

* *Stock semantics* (default in Python 3.0 through 3.13; see `3107`
  and `526`): Annotations are evaluated eagerly, as they are
  encountered in the source code.
* *Stringified annotations* (used with `from __future__ import annotations`
  in Python 3.7 and newer; see `563`): Annotations are stored as
  strings only.
* *Deferred evaluation* (default in Python 3.14 and newer; see `649` and
  `749`): Annotations are evaluated lazily, only when they are accessed.

As an example, consider the following program:

```python
def func(a: Cls) -> None:
    print(a)

class Cls: pass

print(func.__annotations__)
```

This will behave as follows:

* Under stock semantics (Python 3.13 and earlier), it will throw a
  `NameError` at the line where `func` is defined,
  because `Cls` is an undefined name at that point.
* Under stringified annotations (if `from __future__ import annotations`
  is used), it will print `{'a': 'Cls', 'return': 'None'}`.
* Under deferred evaluation (Python 3.14 and later), it will print
  `{'a': <class 'Cls'>, 'return': None}`.

Stock semantics were used when function annotations were first introduced
in Python 3.0 (by `3107`) because this was the simplest, most obvious
way to implement annotations. The same execution model was used when variable
annotations were introduced in Python 3.6 (by `526`). However,
stock semantics caused problems when using annotations as type hints,
such as a need to refer to names that are not yet defined when the
annotation is encountered. In addition, there were performance problems
with executing annotations at module import time. Therefore, in Python 3.7,
`563` introduced the ability to store annotations as strings using the
`from __future__ import annotations` syntax. The plan at the time was to
eventually make this behavior the default, but a problem appeared:
stringified annotations are more difficult to process for those who
introspect annotations at runtime. An alternative proposal, `649`,
introduced the third execution model, deferred evaluation, and was implemented
in Python 3.14. Stringified annotations are still used if
`from __future__ import annotations` is present, but this behavior will
eventually be removed.

---
Source: Python documentation, https://docs.python.org/3/library/annotationlib.html. Licence: PSF License 2, examples 0BSD.
