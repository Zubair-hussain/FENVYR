# unittest --- Unit testing framework: Basic example

The `unittest` module provides a rich set of tools for constructing and
running tests.  This section demonstrates that a small subset of the tools
suffice to meet the needs of most users.

Here is a short script to test three string methods:

```python
import unittest

class TestStringMethods(unittest.TestCase):

    def test_upper(self):
        self.assertEqual('foo'.upper(), 'FOO')

    def test_isupper(self):
        self.assertTrue('FOO'.isupper())
        self.assertFalse('Foo'.isupper())

    def test_split(self):
        s = 'hello world'
        self.assertEqual(s.split(), ['hello', 'world'])
        # check that s.split fails when the separator is not a string
        with self.assertRaises(TypeError):
            s.split(2)

if __name__ == '__main__':
    unittest.main()
```

A test case is created by subclassing `unittest.TestCase`.  The three
individual tests are defined with methods whose names start with the letters
`test`.  This naming convention informs the test runner about which methods
represent tests.

The crux of each test is a call to `TestCase.assertEqual` to check for an
expected result; `TestCase.assertTrue` or `TestCase.assertFalse`
to verify a condition; or `TestCase.assertRaises` to verify that a
specific exception gets raised.  These methods are used instead of the
`assert` statement so the test runner can accumulate all test results
and produce a report.

The `TestCase.setUp` and `TestCase.tearDown` methods allow you
to define instructions that will be executed before and after each test method.
They are covered in more detail in the section `organizing-tests`.

The final block shows a simple way to run the tests. `unittest.main`
provides a command-line interface to the test script.  When run from the command
line, the above script produces an output that looks like this:

```python
...
----------------------------------------------------------------------
Ran 3 tests in 0.000s

OK
```

Passing the `-v` option to your test script will instruct `unittest.main`
to enable a higher level of verbosity, and produce the following output:

```python
test_isupper (__main__.TestStringMethods.test_isupper) ... ok
test_split (__main__.TestStringMethods.test_split) ... ok
test_upper (__main__.TestStringMethods.test_upper) ... ok

----------------------------------------------------------------------
Ran 3 tests in 0.001s

OK
```

The above examples show the most commonly used `unittest` features which
are sufficient to meet many everyday testing needs.  The remainder of the
documentation explores the full feature set from first principles.

Changed in version 3.11
   The behavior of returning a value from a test method (other than the default
   `None` value), is now deprecated.

---
Source: Python documentation, https://docs.python.org/3/library/unittest.html. Licence: PSF License 2, examples 0BSD.
