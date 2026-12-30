# unittest --- Unit testing framework: Command-Line Interface

The unittest module can be used from the command line to run tests from
modules, classes or even individual test methods:

```python
python -m unittest test_module1 test_module2
python -m unittest test_module.TestClass
python -m unittest test_module.TestClass.test_method
```

You can pass in a list with any combination of module names, and fully
qualified class or method names.

Test modules can be specified by file path as well:

```python
python -m unittest tests/test_something.py
```

This allows you to use the shell filename completion to specify the test module.
The file specified must still be importable as a module. The path is converted
to a module name by removing the '.py' and converting path separators into '.'.
If you want to execute a test file that isn't importable as a module you should
execute the file directly instead.

You can run tests with more detail (higher verbosity) by passing in the -v flag:

```python
python -m unittest -v test_module
```

Repeat it for even more detail: `-vv` reports also the individual examples
of a `doctest`.

When executed without arguments `unittest-test-discovery` is started:

```python
python -m unittest
```

For a list of all the command-line options:

```python
python -m unittest -h
```

Changed in version 3.2
   In earlier versions it was only possible to run individual test methods and
   not modules or classes.

New in version 3.14
   Output is colorized by default and can be
   `controlled using environment variables`.

### Command-line options

`unittest` supports these command-line options:

**`-b, --buffer`**

   The standard output and standard error streams are buffered during the test
   run. Output during a passing test is discarded. Output is echoed normally
   on test fail or error and is added to the failure messages.

**`-c, --catch`**

   `Control-C` during the test run waits for the current test to end and then
   reports all the results so far. A second `Control-C` raises the normal
   `KeyboardInterrupt` exception.

   See Signal Handling for the functions that provide this functionality.

**`-f, --failfast`**

   Stop the test run on the first error or failure.

**`-k`**

   Only run test methods and classes that match the pattern or substring.
   This option may be used multiple times, in which case all test cases that
   match any of the given patterns are included.

   Patterns that contain a wildcard character (`*`) are matched against the
   test name using `fnmatch.fnmatchcase`; otherwise simple case-sensitive
   substring matching is used.

   Patterns are matched against the fully qualified test method name as
   imported by the test loader.

   For example, `-k foo` matches `foo_tests.SomeTest.test_something`,
   `bar_tests.SomeTest.test_foo`, but not `bar_tests.FooTest.test_something`.

**`--locals`**

   Show local variables in tracebacks.

**`--durations N`**

   Show the N slowest test cases (N=0 for all).

New in version 3.2
   The command-line options `-b`, `-c` and `-f` were added.

New in version 3.5
   The command-line option `--locals`.

New in version 3.7
   The command-line option `-k`.

New in version 3.12
   The command-line option `--durations`.

The command line can also be used for test discovery, for running all of the
tests in a project or just a subset.

---
Source: Python documentation, https://docs.python.org/3/library/unittest.html. Licence: PSF License 2, examples 0BSD.
