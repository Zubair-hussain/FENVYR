# Built-in Exceptions: Base classes

The following exceptions are used mostly as base classes for other exceptions.

**`BaseException`**

   The base class for all built-in exceptions.  It is not meant to be directly
   inherited by user-defined classes (for that, use `Exception`).  If
   `str` is called on an instance of this class, the representation of
   the argument(s) to the instance are returned, or the empty string when
   there were no arguments.

   **`args`**

      The tuple of arguments given to the exception constructor.  Some built-in
      exceptions (like `OSError`) expect a certain number of arguments and
      assign a special meaning to the elements of this tuple, while others are
      usually called only with a single string giving an error message.

   **`with_traceback(tb)`**

      This method sets *tb* as the new traceback for the exception and returns
      the exception object.  It was more commonly used before the exception
      chaining features of `3134` became available.  The following example
      shows how we can convert an instance of `SomeException` into an
      instance of `OtherException` while preserving the traceback.  Once
      raised, the current frame is pushed onto the traceback of the
      `OtherException`, as would have happened to the traceback of the
      original `SomeException` had we allowed it to propagate to the caller.

```python
try:
    ...
except SomeException:
    tb = sys.exception().__traceback__
    raise OtherException(...).with_traceback(tb)
```

   **`__traceback__`**

      A writable field that holds the
      `traceback object` associated with this
      exception. See also: `raise`.

   **`add_note(note)`**

      Add the string `note` to the exception's notes which appear in the standard
      traceback after the exception string. A `TypeError` is raised if `note`
      is not a string.

      New in version 3.11

   **`__notes__`**

      A list of the notes of this exception, which were added with `add_note`.
      This attribute is created when `add_note` is called.

      New in version 3.11

**`Exception`**

   All built-in, non-system-exiting exceptions are derived from this class.  All
   user-defined exceptions should also be derived from this class.

**`ArithmeticError`**

   The base class for those built-in exceptions that are raised for various
   arithmetic errors: `OverflowError`, `ZeroDivisionError`,
   `FloatingPointError`.

**`BufferError`**

   Raised when a `buffer` related operation cannot be
   performed.

**`LookupError`**

   The base class for the exceptions that are raised when a key or index used on
   a mapping or sequence is invalid: `IndexError`, `KeyError`.  This
   can be raised directly by `codecs.lookup`.

---
Source: Python documentation, https://docs.python.org/3/builtins/exceptions.html. Licence: PSF License 2, examples 0BSD.
