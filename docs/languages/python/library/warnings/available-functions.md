# warnings --- Warning control: Available Functions

**`warn(message, category=None, stacklevel=1, source=None, *, skip_file_prefixes=())`**

   Issue a warning, or maybe ignore it or raise an exception.  The *category*
   argument, if given, must be a `warning category class`; it
   defaults to `UserWarning`.  Alternatively, *message* can be a `Warning` instance,
   in which case *category* will be ignored and `message.__class__` will be used.
   In this case, the message text will be `str(message)`. This function raises an
   exception if the particular warning issued is changed into an error by the
   `warnings filter`.  The *stacklevel* argument can be used by wrapper
   functions written in Python, like this:

```python
def deprecated_api(message):
    warnings.warn(message, DeprecationWarning, stacklevel=2)
```

   This makes the warning refer to `deprecated_api`'s caller, rather than to
   the source of `deprecated_api` itself (since the latter would defeat the
   purpose of the warning message).

   The *skip_file_prefixes* keyword argument can be used to indicate which
   stack frames are ignored when counting stack levels. This can be useful when
   you want the warning to always appear at call sites outside of a package
   when a constant *stacklevel* does not fit all call paths or is otherwise
   challenging to maintain. If supplied, it must be a tuple of strings. When
   prefixes are supplied, stacklevel is implicitly overridden to be ``max(2,
   stacklevel)``. To cause a warning to be attributed to the caller from
   outside of the current package you might write:

```python
# example/lower.py
_warn_skips = (os.path.dirname(__file__),)

def one_way(r_luxury_yacht=None, t_wobbler_mangrove=None):
    if r_luxury_yacht:
        warnings.warn("Please migrate to t_wobbler_mangrove=.",
                      skip_file_prefixes=_warn_skips)

# example/higher.py
from . import lower

def another_way(**kw):
    lower.one_way(**kw)
```

   This makes the warning refer to both the `example.lower.one_way()` and
   `example.higher.another_way()` call sites only from calling code living
   outside of `example` package.

   *source*, if supplied, is the destroyed object which emitted a
   `ResourceWarning`.

   Changed in version 3.6
      Added *source* parameter.

   Changed in version 3.12
      Added *skip_file_prefixes*.

**`warn_explicit(message, category, filename, lineno, module=None, registry=None, module_globals=None, source=None)`**

   This is a low-level interface to the functionality of `warn`, passing in
   explicitly the message, category, filename and line number, and optionally
   other arguments.
   *message* must be a string and *category* a subclass of `Warning` or
   *message* may be a `Warning` instance, in which case *category* will be
   ignored.

   *module*, if supplied, should be the module name.
   If no module is passed, the module regular expression in
   `warnings filter` will be tested against the module
   names constructed from the path components starting from all parent
   directories (with `/__init__.py`, `.py` and, on Windows, `.pyw`
   stripped) and against the filename with `.py` stripped.
   For example, when the filename is `'/path/to/package/module.py'`, it will
   be tested against  `'path.to.package.module'`, `'to.package.module'`
   `'package.module'`, `'module'`, and `'/path/to/package/module'`.

   *registry*, if supplied, should be the `__warningregistry__` dictionary
   of the module.
   If no registry is passed, each warning is treated as the first occurrence,
   that is, filter actions `"default"`, `"module"` and `"once"` are
   handled as `"always"`.

   *module_globals*, if supplied, should be the global namespace in use by the code
   for which the warning is issued.  (This argument is used to support displaying
   source for modules found in zipfiles or other non-filesystem import
   sources).

   *source*, if supplied, is the destroyed object which emitted a
   `ResourceWarning`.

   Changed in version 3.6
      Add the *source* parameter.

   Changed in version 3.15
      If no module is passed, test the filter regular expression against
      module names created from the path, not only the path itself.

**`showwarning(message, category, filename, lineno, file=None, line=None)`**

   Write a warning to a file.  The default implementation calls
   `formatwarning(message, category, filename, lineno, line)` and writes the
   resulting string to *file*, which defaults to `sys.stderr`.  You may replace
   this function with any callable by assigning to `warnings.showwarning`.
   *line* is a line of source code to be included in the warning
   message; if *line* is not supplied, `showwarning` will
   try to read the line specified by *filename* and *lineno*.

**`formatwarning(message, category, filename, lineno, line=None)`**

   Format a warning the standard way.  This returns a string which may contain
   embedded newlines and ends in a newline.  *line* is a line of source code to
   be included in the warning message; if *line* is not supplied,
   `formatwarning` will try to read the line specified by *filename* and
   *lineno*.

**`filterwarnings(action, message='', category=Warning, module='', lineno=0, append=False)`**

   Insert an entry into the list of `warnings filter specifications`.  The entry is inserted at the front by default; if
   *append* is true, it is inserted at the end.  This checks the types of the
   arguments, compiles the *message* and *module* regular expressions, and
   inserts them as a tuple in the list of warnings filters.  Entries closer to
   the front of the list override entries later in the list, if both match a
   particular warning.  Omitted arguments default to a value that matches
   everything.

**`simplefilter(action, category=Warning, lineno=0, append=False)`**

   Insert a simple entry into the list of `warnings filter specifications`.  The meaning of the function parameters is as for
   `filterwarnings`, but regular expressions are not needed as the filter
   inserted always matches any message in any module as long as the category and
   line number match.

**`resetwarnings()`**

   Reset the warnings filter.  This discards the effect of all previous calls to
   `filterwarnings`, including that of the `-W` command line options
   and calls to `simplefilter`.

**`deprecated(message, /, *, category=DeprecationWarning, stacklevel=1, skip_file_prefixes=())`**

   Decorator to indicate that a class, function or overload is deprecated.

   When this decorator is applied to an object,
   deprecation warnings may be emitted at runtime when the object is used.
   `static type checkers`
   will also generate a diagnostic on usage of the deprecated object.

   Usage:

```python
from warnings import deprecated
from typing import overload

@deprecated("Use B instead")
class A:
    pass

@deprecated("Use g instead")
def f():
    pass

@overload
@deprecated("int support is deprecated")
def g(x: int) -> int: ...
@overload
def g(x: str) -> int: ...
```

   The warning specified by *category* will be emitted at runtime
   on use of deprecated objects. For functions, that happens on calls;
   for classes, on instantiation and on creation of subclasses.
   If the *category* is `None`, no warning is emitted at runtime.
   The *stacklevel* and *skip_file_prefixes* entries determine where the
   warning is emitted. If *stacklevel* is `1` (the default), the warning
   is emitted at the direct caller of the deprecated object; if it
   is higher, it is emitted further up the stack.
   Frames in files whose path starts with any of the strings in
   *skip_file_prefixes* are skipped.
   Static type checker behavior is not affected by the *category*,
   *skip_file_prefixes*, and *stacklevel* arguments.

   The deprecation message passed to the decorator is saved in the
   `__deprecated__` attribute on the decorated object.
   If applied to an overload, the decorator
   must be after the `typing.overload` decorator
   for the attribute to exist on the overload as returned by
   `typing.get_overloads`.

   New in version 3.13
      See `702`.

   Changed in version 3.16
      Added *skip_file_prefixes*.

---
Source: Python documentation, https://docs.python.org/3/library/warnings.html. Licence: PSF License 2, examples 0BSD.
