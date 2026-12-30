# pprint --- Data pretty printer: Functions

**`pp(object, stream=None, indent=1, width=80, depth=None, *, \`**

                 compact=False, expand=False, sort_dicts=False, \
                 underscore_numbers=False)

   Prints the formatted representation of *object*, followed by a newline.
   This function may be used in the interactive interpreter
   instead of the `print` function for inspecting values.
   Tip: you can reassign `print = pprint.pp` for use within a scope.

   :param object:
      The object to be printed.

   :param stream:
      A file-like object to which the output will be written
      by calling its `write` method.
      If `None` (the default), `sys.stdout` is used.
   :type stream: `file-like object` | None

   :param int indent:
      The amount of indentation added for each nesting level.

   :param int width:
      The desired maximum number of characters per line in the output.
      If a structure cannot be formatted within the width constraint,
      a best effort will be made.

   :param depth:
      The number of nesting levels which may be printed.
      If the data structure being printed is too deep,
      the next contained level is replaced by `...`.
      If `None` (the default), there is no constraint
      on the depth of the objects being formatted.
   :type depth: int | None

   :param bool compact:
      Control the way long `sequences` are formatted.
      If `False` (the default),
      each item of a sequence will be formatted on a separate line,
      otherwise as many items as will fit within the *width*
      will be formatted on each output line.
      Incompatible with *expand*.

   :param bool expand:
      If `True`,
      opening parentheses and brackets will be followed by a newline and the
      following content will be indented by one level, similar to
      pretty-printed JSON. Incompatible with *compact*.

   :param bool sort_dicts:
      If `True`, dictionaries will be formatted with
      their keys sorted, otherwise
      they will be displayed in insertion order (the default).

   :param bool underscore_numbers:
      If `True,
      integers will be formatted with the ` character for a thousands separator,
      otherwise underscores are not displayed (the default).

   >>> import pprint
   >>> stuff = ['spam', 'eggs', 'lumberjack', 'knights', 'ni']
   >>> stuff.insert(0, stuff)
   >>> pprint.pp(stuff)
   [<Recursion on list with id=...>,
    'spam',
    'eggs',
    'lumberjack',
    'knights',
    'ni']

   New in version 3.8

   Changed in version 3.10
      Added the *underscore_numbers* parameter.

   Changed in version 3.11
      No longer attempts to write to `sys.stdout` if it is `None`.

   Changed in version 3.15
      Added the *expand* parameter.

**`pprint(object, stream=None, indent=1, width=80, depth=None, *, \`**

                     compact=False, expand=False, sort_dicts=True, \
                     underscore_numbers=False)

   Alias for `pprint.pp` with *sort_dicts* set to `True` by default,
   which would automatically sort the dictionaries' keys,
   you might want to use `pprint.pp` instead where it is `False` by default.

**`pformat(object, indent=1, width=80, depth=None, *, \`**

                      compact=False, expand=False, sort_dicts=True, \
                      underscore_numbers=False)

   Return the formatted representation of *object* as a string.  *indent*,
   *width*, *depth*, *compact*, *expand*, *sort_dicts* and *underscore_numbers* are
   passed to the `PrettyPrinter` constructor as formatting parameters
   and their meanings are as described in the documentation above.

**`isreadable(object)`**

   Determine if the formatted representation of *object* is "readable", or can be
   used to reconstruct the value using `eval`.  This always returns `False`
   for recursive objects.

      >>> pprint.isreadable(stuff)
      False

**`isrecursive(object)`**

   Determine if *object* requires a recursive representation.  This function is
   subject to the same limitations as noted in `saferepr` below and may raise an
   `RecursionError` if it fails to detect a recursive object.

**`saferepr(object)`**

   Return a string representation of *object*, protected against recursion in
   some common data structures, namely instances of `dict`, `list`
   and `tuple` or subclasses whose `__repr__` has not been overridden.  If the
   representation of object exposes a recursive entry, the recursive reference
   will be represented as `<Recursion on typename with id=number>`.  The
   representation is not otherwise formatted.

   >>> pprint.saferepr(stuff)
   "[<Recursion on list with id=...>, 'spam', 'eggs', 'lumberjack', 'knights', 'ni']"

---
Source: Python documentation, https://docs.python.org/3/library/pprint.html. Licence: PSF License 2, examples 0BSD.
