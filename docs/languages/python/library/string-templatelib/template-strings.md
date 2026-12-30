# string.templatelib --- Support for template string literals: Template strings

New in version 3.14

Template strings are a mechanism for custom string processing.
They have the full flexibility of Python's `f-strings`,
but return a `Template` instance that gives access
to the static and interpolated (in curly brackets) parts of a string
*before* they are combined.

To write a t-string, use a `'t'` prefix instead of an `'f'`, like so:

```python
>>> pi = 3.14
>>> t't-strings are new in Python {pi!s}!'
Template(
   strings=('t-strings are new in Python ', '!'),
   interpolations=(Interpolation(3.14, 'pi', 's', ''),)
)
```

---
Source: Python documentation, https://docs.python.org/3/library/string.templatelib.html. Licence: PSF License 2, examples 0BSD.
