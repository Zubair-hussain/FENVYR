# __main__ --- Top-level code environment: __main__.py in Python Packages

If you are not familiar with Python packages, see section `tut-packages`
of the tutorial.  Most commonly, the `__main__.py` file is used to provide
a command-line interface for a package. Consider the following hypothetical
package, "bandclass":

```text
bandclass
  ├── __init__.py
  ├── __main__.py
  └── student.py
```

`__main__.py` will be executed when the package itself is invoked
directly from the command line using the `-m` flag. For example:

```shell-session
$ python -m bandclass
```

This command will cause `__main__.py` to run. How you utilize this mechanism
will depend on the nature of the package you are writing, but in this
hypothetical case, it might make sense to allow the teacher to search for
students:

```python
# bandclass/__main__.py

import sys
from .student import search_students

student_name = sys.argv[1] if len(sys.argv) >= 2 else ''
print(f'Found student: {search_students(student_name)}')
```

Note that `from .student import search_students` is an example of a relative
import.  This import style can be used when referencing modules within a
package.  For more details, see `intra-package-references` in the
`tut-modules` section of the tutorial.

### Idiomatic Usage

The content of `__main__.py` typically isn't fenced with an
`if __name__ == '__main__'` block.  Instead, those files are kept
short and import functions to execute from other modules.  Those other modules can then be
easily unit-tested and are properly reusable.

If used, an `if __name__ == '__main__'` block will still work as expected
for a `__main__.py` file within a package, because its `__name__`
attribute will include the package's path if imported:

```python
>>> import asyncio.__main__
>>> asyncio.__main__.__name__
'asyncio.__main__'
```

This won't work for `__main__.py` files in the root directory of a
`.zip` file though.  Hence, for consistency, a minimal `__main__.py`
without a `__name__` check is preferred.

**See also:**

   See `venv` for an example of a package with a minimal `__main__.py`
   in the standard library. It doesn't contain a `if __name__ == '__main__'`
   block. You can invoke it with `python -m venv [directory]`.

   See `runpy` for more details on the `-m` flag to the
   interpreter executable.

   See `zipapp` for how to run applications packaged as *.zip* files. In
   this case Python looks for a `__main__.py` file in the root directory of
   the archive.

---
Source: Python documentation, https://docs.python.org/3/library/__main__.html. Licence: PSF License 2, examples 0BSD.
