# Annotations best practices: Manually Un-Stringizing Stringized Annotations

In situations where some annotations may be "stringized",
and you wish to evaluate those strings to produce the
Python values they represent, it really is best to
call `inspect.get_annotations` to do this work
for you.

If you're using Python 3.9 or older, or if for some reason
you can't use `inspect.get_annotations`, you'll need
to duplicate its logic.  You're encouraged to examine the
implementation of `inspect.get_annotations` in the
current Python version and follow a similar approach.

In a nutshell, if you wish to evaluate a stringized annotation
on an arbitrary object `o`:

* If `o` is a module, use `o.__dict__` as the
  `globals` when calling `eval`.
* If `o` is a class, use `sys.modules[o.__module__].__dict__`
  as the `globals`, and `dict(vars(o))` as the `locals`,
  when calling `eval`.
* If `o` is a wrapped callable using `functools.update_wrapper`,
  `functools.wraps`, or `functools.partial`, iteratively
  unwrap it by accessing either `o.__wrapped__` or `o.func` as
  appropriate, until you have found the root unwrapped function.
* If `o` is a callable (but not a class), use
  `o.__globals__` as the globals when calling
  `eval`.

However, not all string values used as annotations can
be successfully turned into Python values by `eval`.
String values could theoretically contain any valid string,
and in practice there are valid use cases for type hints that
require annotating with string values that specifically
*can't* be evaluated.  For example:

* `604` union types using `|`, before support for this
  was added to Python 3.10.
* Definitions that aren't needed at runtime, only imported
  when `typing.TYPE_CHECKING` is true.

If `eval` attempts to evaluate such values, it will
fail and raise an exception.  So, when designing a library
API that works with annotations, it's recommended to only
attempt to evaluate string values when explicitly requested
to by the caller.

---
Source: Python documentation, https://docs.python.org/3/howto/annotations.html. Licence: PSF License 2, examples 0BSD.
