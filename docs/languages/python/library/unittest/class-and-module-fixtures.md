# unittest --- Unit testing framework: Class and Module Fixtures

Class and module level fixtures are implemented in `TestSuite`. When
the test suite encounters a test from a new class then
`TestCase.tearDownClass` from the previous class (if there is one)
is called, followed by `TestCase.setUpClass` from the new class.

Similarly if a test is from a different module from the previous test then
`tearDownModule` from the previous module is run, followed by
`setUpModule` from the new module.

After all the tests have run the final `tearDownClass` and
`tearDownModule` are run.

Note that shared fixtures do not play well with [potential] features like test
parallelization and they break test isolation. They should be used with care.

The default ordering of tests created by the unittest test loaders is to group
all tests from the same modules and classes together. This will lead to
`setUpClass` / `setUpModule` (etc) being called exactly once per class and
module. If you randomize the order, so that tests from different modules and
classes are adjacent to each other, then these shared fixture functions may be
called multiple times in a single test run.

Shared fixtures are not intended to work with suites with non-standard
ordering. A `BaseTestSuite` still exists for frameworks that don't want to
support shared fixtures.

If there are any exceptions raised during one of the shared fixture functions
the test is reported as an error. Because there is no corresponding test
instance an `_ErrorHolder` object (that has the same interface as a
`TestCase`) is created to represent the error. If you are just using
the standard unittest test runner then this detail doesn't matter, but if you
are a framework author it may be relevant.

### setUpClass and tearDownClass

These must be implemented as class methods:

```python
import unittest

class Test(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls._connection = createExpensiveConnectionObject()

    @classmethod
    def tearDownClass(cls):
        cls._connection.destroy()
```

If you want the `setUpClass` and `tearDownClass` on base classes called
then you must call up to them yourself. The implementations in
`TestCase` are empty.

If an exception is raised during a `setUpClass` then the tests in the class
are not run and the `tearDownClass` is not run. Skipped classes will not
have `setUpClass` or `tearDownClass` run. If the exception is a
`SkipTest` exception then the class will be reported as having been skipped
instead of as an error.

### setUpModule and tearDownModule

**`setUpModule`**

              tearDownModule

These should be implemented as functions:

```python
def setUpModule():
    createConnection()

def tearDownModule():
    closeConnection()
```

If an exception is raised in a `setUpModule` then none of the tests in the
module will be run and the `tearDownModule` will not be run. If the exception is a
`SkipTest` exception then the module will be reported as having been skipped
instead of as an error.

To add cleanup code that must be run even in the case of an exception, use
`addModuleCleanup`:

**`addModuleCleanup(function, /, *args, **kwargs)`**

   Add a function to be called after `tearDownModule` to cleanup
   resources used during the test class. Functions will be called in reverse
   order to the order they are added (`LIFO (last-in, first-out)`).
   They are called with any arguments and keyword arguments passed into
   `addModuleCleanup` when they are added.

   If `setUpModule` fails, meaning that `tearDownModule` is not
   called, then any cleanup functions added will still be called.

   New in version 3.8

**`enterModuleContext(cm)`**

   Enter the supplied `context manager`.  If successful, also
   add its `object.__exit__` method as a cleanup function by
   `addModuleCleanup` and return the result of the
   `object.__enter__` method.

   New in version 3.11

**`doModuleCleanups()`**

   This function is called unconditionally after `tearDownModule`, or
   after `setUpModule` if `setUpModule` raises an exception.

   It is responsible for calling all the cleanup functions added by
   `addModuleCleanup`. If you need cleanup functions to be called
   *prior* to `tearDownModule` then you can call
   `doModuleCleanups` yourself.

   `doModuleCleanups` pops methods off the stack of cleanup
   functions one at a time, so it can be called at any time.

   New in version 3.8

---
Source: Python documentation, https://docs.python.org/3/library/unittest.html. Licence: PSF License 2, examples 0BSD.
