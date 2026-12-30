# The import system: References

The import machinery has evolved considerably since Python's early days.  The
original [specification for packages](https://www.python.org/doc/essays/packages/) is still available to read,
although some details have changed since the writing of that document.

The original specification for `sys.meta_path` was `302`, with
subsequent extension in `420`.

`420` introduced `namespace packages` for
Python 3.3.  `420` also introduced the `find_loader` protocol as an
alternative to `find_module`.

`366` describes the addition of the `__package__` attribute for
explicit relative imports in main modules.

`328` introduced absolute and explicit relative imports and initially
proposed `__name__` for semantics `366` would eventually specify for
`__package__`.

`338` defines executing modules as scripts.

`451` adds the encapsulation of per-module import state in spec
objects.  It also off-loads most of the boilerplate responsibilities of
loaders back onto the import machinery.  These changes allow the
deprecation of several APIs in the import system and also addition of new
methods to finders and loaders.

---
Source: Python documentation, https://docs.python.org/3/reference/import.html. Licence: PSF License 2, examples 0BSD.
