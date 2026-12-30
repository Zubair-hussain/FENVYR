# string.templatelib --- Support for template string literals: Helper functions

**`convert(obj, /, conversion)`**

   Applies formatted string literal `conversion`
   semantics to the given object *obj*.
   This is frequently useful for custom template string processing logic.

   Three conversion flags are currently supported:

   * `'s'` which calls `str` on the value (like `s`),
   * `'r'` which calls `repr` (like `r`), and
   * `'a'` which calls `ascii` (like `a`).

   If the conversion flag is `None`, *obj* is returned unchanged.

---
Source: Python documentation, https://docs.python.org/3/library/string.templatelib.html. Licence: PSF License 2, examples 0BSD.
