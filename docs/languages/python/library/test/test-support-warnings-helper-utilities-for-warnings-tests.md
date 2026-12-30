# test --- Regression tests package for Python: test.support.warnings_helper --- Utilities for warnings tests

**`test.support.warnings_helper`**

The `test.support.warnings_helper` module provides support for warnings tests.

New in version 3.10

**`ignore_warnings(*, category)`**

   Suppress warnings that are instances of *category*,
   which must be `Warning` or a subclass.
   Roughly equivalent to `warnings.catch_warnings`
   with `warnings.simplefilter('ignore', category=category)`.
   For example:

```python
@warning_helper.ignore_warnings(category=DeprecationWarning)
def test_suppress_warning():
    # do something
```

   New in version 3.8

**`check_no_resource_warning(testcase)`**

   Context manager to check that no `ResourceWarning` was raised.  You
   must remove the object which may emit `ResourceWarning` before the
   end of the context manager.

**`check_syntax_warning(testcase, statement, errtext='', *, lineno=1, offset=None)`**

   Test for syntax warning in *statement* by attempting to compile *statement*.
   Test also that the `SyntaxWarning` is emitted only once, and that it
   will be converted to a `SyntaxError` when turned into error.
   *testcase* is the `unittest` instance for the test.  *errtext* is the
   regular expression which should match the string representation of the
   emitted `SyntaxWarning` and raised `SyntaxError`.  If *lineno*
   is not `None`, compares to the line of the warning and exception.
   If *offset* is not `None`, compares to the offset of the exception.

   New in version 3.8

**`check_warnings(*filters, quiet=True)`**

   A convenience wrapper for `warnings.catch_warnings` that makes it
   easier to test that a warning was correctly raised.  It is approximately
   equivalent to calling `warnings.catch_warnings(record=True)` with
   `warnings.simplefilter` set to `always` and with the option to
   automatically validate the results that are recorded.

   `check_warnings` accepts 2-tuples of the form ``("message regexp",
   WarningCategory)`` as positional arguments. If one or more *filters* are
   provided, or if the optional keyword argument *quiet* is `False`,
   it checks to make sure the warnings are as expected:  each specified filter
   must match at least one of the warnings raised by the enclosed code or the
   test fails, and if any warnings are raised that do not match any of the
   specified filters the test fails.  To disable the first of these checks,
   set *quiet* to `True`.

   If no arguments are specified, it defaults to:

```python
check_warnings(("", Warning), quiet=True)
```

   In this case all warnings are caught and no errors are raised.

   On entry to the context manager, a `WarningsRecorder` instance is
   returned. The recorded warnings are available via its
   `WarningsRecorder.warnings` attribute, and its
   `WarningsRecorder.reset` method discards previously recorded warnings.

   The context manager is designed to be used like this:

```python
with check_warnings(("assertion is always true", SyntaxWarning),
                    ("", UserWarning)):
    exec('assert(False, "Hey!")')
    warnings.warn(UserWarning("Hide me!"))
```

   In this case if either warning was not raised, or some other warning was
   raised, `check_warnings` would raise an error.

   When a test needs to look more deeply into the warnings, rather than
   just checking whether or not they occurred, code like this can be used:

```python
with check_warnings(quiet=True) as w:
    warnings.warn("foo")
    assert str(w.message) == "foo"
    warnings.warn("bar")
    assert str(w.message) == "bar"
    assert str(w.warnings[0].message) == "foo"
    assert str(w.warnings[1].message) == "bar"
    w.reset()
    assert len(w.warnings) == 0
```

   Here all warnings will be caught, and the test code tests the captured
   warnings directly.

   Changed in version 3.2
      New optional arguments *filters* and *quiet*.

**`WarningsRecorder(warnings_list)`**

   Class used to record warnings for unit tests. Wraps the warnings list
   returned by `warnings.catch_warnings` when recording is enabled.
   `check_warnings` returns an instance of this class.

   As a convenience, the attributes of the object representing the most recent
   warning can also be accessed directly through the recorder object.
   If no warning has been raised since the recorder was created or last reset,
   these attributes return `None`.

   **`warnings`**

      A list of warnings recorded since the recorder was created or last reset.

   **`reset()`**

      Discard previously recorded warnings from the recorder's view.
      The underlying warnings list is not modified.

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
