# inspect --- Inspect live objects: Classes and functions

**`getclasstree(classes, unique=False)`**

   Arrange the given list of classes into a hierarchy of nested lists. Where a
   nested list appears, it contains classes derived from the class whose entry
   immediately precedes the list.  Each entry is a 2-tuple containing a class and a
   tuple of its base classes.  If the *unique* argument is true, exactly one entry
   appears in the returned structure for each class in the given list.  Otherwise,
   classes using multiple inheritance and their descendants will appear multiple
   times.

**`getfullargspec(func, *, annotation_format=Format.VALUE)`**

   Get the names and default values of a Python function's parameters.  A
   `named tuple` is returned:

   ``FullArgSpec(args, varargs, varkw, defaults, kwonlyargs, kwonlydefaults,
   annotations)``

   *args* is a list of the positional parameter names.
   *varargs* is the name of the `*` parameter or `None` if arbitrary
   positional arguments are not accepted.
   *varkw* is the name of the `**` parameter or `None` if arbitrary
   keyword arguments are not accepted.
   *defaults* is an *n*-tuple of default argument values corresponding to the
   last *n* positional parameters, or `None` if there are no such defaults
   defined.
   *kwonlyargs* is a list of keyword-only parameter names in declaration order.
   *kwonlydefaults* is a dictionary mapping parameter names from *kwonlyargs*
   to the default values used if no argument is supplied.
   *annotations* is a dictionary mapping parameter names to annotations.
   The special key `"return"` is used to report the function return value
   annotation (if any).

   Note that `signature` and
   `Signature Object` provide the recommended
   API for callable introspection, and support additional behaviours (like
   positional-only arguments) that are sometimes encountered in extension module
   APIs. This function is retained primarily for use in code that needs to
   maintain compatibility with the Python 2 `inspect` module API.

   A member of the
   `annotationlib.Format` enum can be passed to the
   *annotation_format* parameter to control the format of the returned
   annotations. For example, use
   `annotation_format=annotationlib.Format.STRING` to return annotations in string
   format. Note that with the default `VALUE` format, creation of some argspecs
   may raise an exception.

   Changed in version 3.4
      This function is now based on `signature`, but still ignores
      `__wrapped__` attributes and includes the already bound first
      parameter in the signature output for bound methods.

   Changed in version 3.6
      This method was previously documented as deprecated in favour of
      `signature` in Python 3.5, but that decision has been reversed
      in order to restore a clearly supported standard interface for
      single-source Python 2/3 code migrating away from the legacy
      `getargspec` API.

   Changed in version 3.7
      Python only explicitly guaranteed that it preserved the declaration
      order of keyword-only parameters as of version 3.7, although in practice
      this order had always been preserved in Python 3.

   Changed in version 3.15
      The *annotation_format* parameter was added.

**`getargvalues(frame)`**

   Get information about arguments passed into a particular frame.  A
   `named tuple` `ArgInfo(args, varargs, keywords, locals)` is
   returned. *args* is a list of the argument names.  *varargs* and *keywords*
   are the names of the `*` and `**` arguments or `None`.  *locals* is the
   locals dictionary of the given frame.

   **Note:**
      This function was inadvertently marked as deprecated in Python 3.5.

**`formatargvalues(args[, varargs, varkw, locals, formatarg, formatvarargs, formatvarkw, formatvalue])`**

   Format a pretty argument spec from the four values returned by
   `getargvalues`.  The format\* arguments are the corresponding optional
   formatting functions that are called to turn names and values into strings.

   Arguments whose names are absent from *locals*, including `*` and `**`
   arguments, are displayed with a value of `<deleted>`. A custom *formatvalue*
   function receives a placeholder object whose `repr` is `<deleted>`
   for these arguments.

   **Note:**
      This function was inadvertently marked as deprecated in Python 3.5.

**`getmro(cls)`**

   Return a tuple of class cls's base classes, including cls, in method resolution
   order.  No class appears more than once in this tuple. Note that the method
   resolution order depends on cls's type.  Unless a very peculiar user-defined
   metatype is in use, cls will be the first element of the tuple.

**`getcallargs(func, /, *args, **kwds)`**

   Bind the *args* and *kwds* to the argument names of the Python function or
   method *func*, as if it was called with them. For bound methods, bind also the
   first argument (typically named `self`) to the associated instance. A dict
   is returned, mapping the argument names (including the names of the `*` and
   `**` arguments, if any) to their values from *args* and *kwds*. In case of
   invoking *func* incorrectly, i.e. whenever `func(*args, **kwds)` would raise
   an exception because of incompatible signature, an exception of the same type
   and the same or similar message is raised. For example:

```python
>>> from inspect import getcallargs
>>> def f(a, b=1, *pos, **named):
...     pass
...
>>> getcallargs(f, 1, 2, 3) == {'a': 1, 'named': {}, 'b': 2, 'pos': (3,)}
True
>>> getcallargs(f, a=2, x=4) == {'a': 2, 'named': {'x': 4}, 'b': 1, 'pos': ()}
True
>>> getcallargs(f)
Traceback (most recent call last):
...
TypeError: f() missing 1 required positional argument: 'a'
```

   New in version 3.2

   Deprecated since version 3.5
      Use `Signature.bind` and `Signature.bind_partial` instead.

**`getclosurevars(func)`**

   Get the mapping of external name references in a Python function or
   method *func* to their current values. A
   `named tuple` `ClosureVars(nonlocals, globals, builtins, unbound)`
   is returned. *nonlocals* maps referenced names to lexical closure
   variables, *globals* to the function's module globals and *builtins* to
   the builtins visible from the function body. *unbound* is the set of names
   referenced in the function that could not be resolved at all given the
   current module globals and builtins.

   `TypeError` is raised if *func* is not a Python function or method.

   New in version 3.3

**`unwrap(func, *, stop=None)`**

   Get the object wrapped by *func*. It follows the chain of `__wrapped__`
   attributes returning the last object in the chain.

   *stop* is an optional callback accepting an object in the wrapper chain
   as its sole argument that allows the unwrapping to be terminated early if
   the callback returns a true value. If the callback never returns a true
   value, the last object in the chain is returned as usual. For example,
   `signature` uses this to stop unwrapping if any object in the
   chain has a `__signature__` attribute defined.

   `ValueError` is raised if a cycle is encountered.

   New in version 3.4

**`get_annotations(obj, *, globals=None, locals=None, eval_str=False, format=annotationlib.Format.VALUE)`**

   Compute the annotations dict for an object.

   This is an alias for `annotationlib.get_annotations`; see the documentation
   of that function for more information.

   **Caution:**

      This function may execute arbitrary code contained in annotations.
      See `annotationlib-security` for more information.

   New in version 3.10

   Changed in version 3.14
      This function is now an alias for `annotationlib.get_annotations`.
      Calling it as `inspect.get_annotations` will continue to work.

---
Source: Python documentation, https://docs.python.org/3/library/inspect.html. Licence: PSF License 2, examples 0BSD.
