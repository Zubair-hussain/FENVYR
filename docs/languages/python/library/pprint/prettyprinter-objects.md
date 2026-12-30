# pprint --- Data pretty printer: PrettyPrinter Objects

**`PrettyPrinter(indent=1, width=80, depth=None, stream=None, *, \`**

                         compact=False, expand=False, sort_dicts=True, \
                         underscore_numbers=False)

   Construct a `PrettyPrinter` instance.

   Arguments have the same meaning as for `pprint.pp`.
   Note that they are in a different order, and that *sort_dicts* defaults to `True`.

   >>> import pprint
   >>> stuff = ['spam', 'eggs', 'lumberjack', 'knights', 'ni']
   >>> stuff.insert(0, stuff[:])
   >>> pp = pprint.PrettyPrinter(indent=4)
   >>> pp.pprint(stuff)
   [   ['spam', 'eggs', 'lumberjack', 'knights', 'ni'],
       'spam',
       'eggs',
       'lumberjack',
       'knights',
       'ni']
   >>> pp = pprint.PrettyPrinter(width=41, compact=True)
   >>> pp.pprint(stuff)
   [['spam', 'eggs', 'lumberjack',
     'knights', 'ni'],
    'spam', 'eggs', 'lumberjack', 'knights',
    'ni']
   >>> pp = pprint.PrettyPrinter(width=41, expand=True, indent=3)
   >>> pp.pprint(stuff)
   [
      [
         'spam',
         'eggs',
         'lumberjack',
         'knights',
         'ni',
      ],
      'spam',
      'eggs',
      'lumberjack',
      'knights',
      'ni',
   ]
   >>> tup = ('spam', ('eggs', ('lumberjack', ('knights', ('ni', ('dead',
   ... ('parrot', ('fresh fruit',))))))))
   >>> pp = pprint.PrettyPrinter(depth=6)
   >>> pp.pprint(tup)
   ('spam', ('eggs', ('lumberjack', ('knights', ('ni', ('dead', (...)))))))

   Changed in version 3.4
      Added the *compact* parameter.

   Changed in version 3.8
      Added the *sort_dicts* parameter.

   Changed in version 3.10
      Added the *underscore_numbers* parameter.

   Changed in version 3.11
      No longer attempts to write to `sys.stdout` if it is `None`.

   Changed in version 3.15
      Added the *expand* parameter.

`PrettyPrinter` instances have the following methods:

**`PrettyPrinter.pformat(object)`**

   Return the formatted representation of *object*.  This takes into account the
   options passed to the `PrettyPrinter` constructor.

**`PrettyPrinter.pprint(object)`**

   Print the formatted representation of *object* on the configured stream,
   followed by a newline.

The following methods provide the implementations for the corresponding
functions of the same names.  Using these methods on an instance is slightly
more efficient since new `PrettyPrinter` objects don't need to be
created.

**`PrettyPrinter.isreadable(object)`**

   Determine if the formatted representation of the object is "readable," or can be
   used to reconstruct the value using `eval`.  Note that this returns
   `False` for recursive objects.  If the *depth* parameter of the
   `PrettyPrinter` is set and the object is deeper than allowed, this
   returns `False`.

**`PrettyPrinter.isrecursive(object)`**

   Determine if the object requires a recursive representation.

This method is provided as a hook to allow subclasses to modify the way objects
are converted to strings.  The default implementation uses the internals of the
`saferepr` implementation.

**`PrettyPrinter.format(object, context, maxlevels, level)`**

   Returns three values: the formatted version of *object* as a string, a flag
   indicating whether the result is readable, and a flag indicating whether
   recursion was detected.  The first argument is the object to be presented.  The
   second is a dictionary which contains the `id` of objects that are part of
   the current presentation context (direct and indirect containers for *object*
   that are affecting the presentation) as the keys; if an object needs to be
   presented which is already represented in *context*, the third return value
   should be `True`.  Recursive calls to the `.format` method should add
   additional entries for containers to this dictionary.  The third argument,
   *maxlevels*, gives the requested limit to recursion; this will be `0` if there
   is no requested limit.  This argument should be passed unmodified to recursive
   calls. The fourth argument, *level*, gives the current level; recursive calls
   should be passed a value less than that of the current call.

---
Source: Python documentation, https://docs.python.org/3/library/pprint.html. Licence: PSF License 2, examples 0BSD.
