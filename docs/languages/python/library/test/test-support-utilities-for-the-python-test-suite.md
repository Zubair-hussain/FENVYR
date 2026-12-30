# test --- Regression tests package for Python: test.support --- Utilities for the Python test suite

**`test.support`**

The `test.support` module provides support for Python's regression
test suite.

**Note:**

   `test.support` is not a public module.  It is documented here to help
   Python developers write tests.  The API of this module is subject to change
   without backwards compatibility concerns between releases.

This module defines the following exceptions:

**`TestFailed`**

   Exception to be raised when a test fails. This is deprecated in favor of
   `unittest`\ -based tests and `unittest.TestCase`'s assertion
   methods.

**`ResourceDenied`**

   Subclass of `unittest.SkipTest`. Raised when a resource (such as a
   network connection) is not available. Raised by the `requires`
   function.

The `test.support` module defines the following constants:

**`verbose`**

   How verbose the output is: the number of `-v` options which
   `test.regrtest` was run with, and therefore `0` when verbose output
   is not enabled.  Should be checked when more detailed information is
   desired about a running test.

**`is_jython`**

   `True` if the running interpreter is Jython.

**`is_android`**

   `True` if `sys.platform` is `android`.

**`is_emscripten`**

   `True` if `sys.platform` is `emscripten`.

**`is_wasi`**

   `True` if `sys.platform` is `wasi`.

**`is_apple_mobile`**

   `True` if `sys.platform` is `ios`, `tvos`, or `watchos`.

**`is_apple`**

   `True` if `sys.platform` is `darwin` or `is_apple_mobile` is `True`.

**`unix_shell`**

   Path for shell if not on Windows; otherwise `None`.

**`LOOPBACK_TIMEOUT`**

   Timeout in seconds for tests using a network server listening on the network
   local loopback interface like `127.0.0.1`.

   The timeout is long enough to prevent test failure: it takes into account
   that the client and the server can run in different threads or even
   different processes.

   The timeout should be long enough for `socket.socket.connect`,
   `socket.socket.recv` and `socket.socket.send` methods of
   `socket.socket`.

   Its default value is 10 seconds.

   See also `INTERNET_TIMEOUT`.

**`INTERNET_TIMEOUT`**

   Timeout in seconds for network requests going to the internet.

   The timeout is short enough to prevent a test to wait for too long if the
   internet request is blocked for whatever reason.

   Usually, a timeout using `INTERNET_TIMEOUT` should not mark a test as
   failed, but skip the test instead: see
   `test.support.socket_helper.transient_internet`.

   Its default value is 1 minute.

   See also `LOOPBACK_TIMEOUT`.

**`SHORT_TIMEOUT`**

   Timeout in seconds to mark a test as failed if the test takes "too long".

   The timeout value depends on the regrtest `--timeout` command line option.

   If a test using `SHORT_TIMEOUT` starts to fail randomly on slow
   buildbots, use `LONG_TIMEOUT` instead.

   Its default value is 30 seconds.

**`LONG_TIMEOUT`**

   Timeout in seconds to detect when a test hangs.

   It is long enough to reduce the risk of test failure on the slowest Python
   buildbots. It should not be used to mark a test as failed if the test takes
   "too long".  The timeout value depends on the regrtest `--timeout` command
   line option.

   Its default value is 5 minutes.

   See also `LOOPBACK_TIMEOUT`, `INTERNET_TIMEOUT` and
   `SHORT_TIMEOUT`.

**`PGO`**

   Set when tests can be skipped when they are not useful for PGO.

**`PIPE_MAX_SIZE`**

   A constant that is likely larger than the underlying OS pipe buffer size,
   to make writes blocking.

**`Py_DEBUG`**

   `True` if Python was built with the `Py_DEBUG` macro
   defined, that is, if
   Python was `built in debug mode`.

   New in version 3.12

**`SOCK_MAX_SIZE`**

   A constant that is likely larger than the underlying OS socket buffer size,
   to make writes blocking.

**`TEST_SUPPORT_DIR`**

   Set to the top level directory that contains `test.support`.

**`TEST_HOME_DIR`**

   Set to the top level directory for the test package.

**`TEST_DATA_DIR`**

   Set to the `data` directory within the test package.

**`MAX_Py_ssize_t`**

   Set to `sys.maxsize` for big memory tests.

**`max_memuse`**

   Set by `set_memlimit` as the memory limit for big memory tests.
   Limited by `MAX_Py_ssize_t`.

**`real_max_memuse`**

   Set by `set_memlimit` as the memory limit for big memory tests.  Not
   limited by `MAX_Py_ssize_t`.

**`MISSING_C_DOCSTRINGS`**

   Set to `True` if Python is built without docstrings (the
   `WITH_DOC_STRINGS` macro is not defined).
   See the `configure --without-doc-strings` option.

   See also the `HAVE_DOCSTRINGS` variable.

**`HAVE_DOCSTRINGS`**

   Set to `True` if function docstrings are available.
   See the `python -OO` option, which strips docstrings of functions implemented in Python.

   See also the `MISSING_C_DOCSTRINGS` variable.

**`TEST_HTTP_URL`**

   Define the URL of a dedicated HTTP server for the network tests.

**`ALWAYS_EQ`**

   Object that is equal to anything.  Used to test mixed type comparison.

**`NEVER_EQ`**

   Object that is not equal to anything (even to `ALWAYS_EQ`).
   Used to test mixed type comparison.

**`LARGEST`**

   Object that is greater than anything (except itself).
   Used to test mixed type comparison.

**`SMALLEST`**

   Object that is less than anything (except itself).
   Used to test mixed type comparison.

The `test.support` module defines the following functions:

**`busy_retry(timeout, err_msg=None, /, *, error=True)`**

   Run the loop body until `break` stops the loop.

   After *timeout* seconds, raise an `AssertionError` if *error* is true,
   or just stop the loop if *error* is false.

   Example:

```python
for _ in support.busy_retry(support.SHORT_TIMEOUT):
    if check():
        break
```

   Example of error=False usage:

```python
for _ in support.busy_retry(support.SHORT_TIMEOUT, error=False):
    if check():
        break
else:
    raise RuntimeError('my custom error')
```

**`sleeping_retry(timeout, err_msg=None, /, *, init_delay=0.010, max_delay=1.0, error=True)`**

   Wait strategy that applies exponential backoff.

   Run the loop body until `break` stops the loop. Sleep at each loop
   iteration, but not at the first iteration. The sleep delay is doubled at
   each iteration (up to *max_delay* seconds).

   See `busy_retry` documentation for the parameters usage.

   Example raising an exception after SHORT_TIMEOUT seconds:

```python
for _ in support.sleeping_retry(support.SHORT_TIMEOUT):
    if check():
        break
```

   Example of error=False usage:

```python
for _ in support.sleeping_retry(support.SHORT_TIMEOUT, error=False):
    if check():
        break
else:
    raise RuntimeError('my custom error')
```

**`is_resource_enabled(resource)`**

   Return `True` if *resource* is enabled and available. The list of
   available resources is only set when `test.regrtest` is executing the
   tests.

**`get_resource_value(resource)`**

   Return the value specified for *resource* (as `-u {resource}={value}`).
   Return `None` if *resource* is disabled or no value is specified.

**`python_is_optimized()`**

   Return `True` if Python was not built with `-O0` or `-Og`.

**`with_pymalloc()`**

   Return `True` if Python was built with `pymalloc` enabled
   and is not a `free-threaded build`.

**`requires(resource, msg=None)`**

   Raise `ResourceDenied` if *resource* is not available. *msg* is the
   argument to `ResourceDenied` if it is raised. Always returns
   `True` if called by a function whose `__name__` is `'__main__'`.
   Used when tests are executed by `test.regrtest`.

   If called at the top level, sets label "requires\_\ *resource*" on the module.

**`sortdict(dict)`**

   Return a repr of *dict* with keys sorted.

**`findfile(filename, subdir=None)`**

   Return the path to the file named *filename*. If no match is found
   *filename* is returned. This does not equal a failure since it could be the
   path to the file.

   Setting *subdir* indicates a relative path to use to find the file
   rather than looking directly in the path directories.

**`mark(label, value=True, /)`**

   Add a label to a test.  Use `@mark('label')` as a decorator of a test
   method or class.

   The optional *value* (`True` by default) is matched on the command line
   by `--label label=value`, whereas `--label label` matches any value.

   Many `test.support` decorators like `requires_resource`,
   `test.support.cpython_only` or `bigmemtest` add labels
   automatically.

**`mark_module(label, value=True, /, *, globals=None)`**

   Add a label to every test of a module.  Call it at the module level:

```python
test.support.mark_module('pickletest')
```

   The module is the caller, unless its `globals` dict is passed as the
   *globals* argument.

**`get_pagesize()`**

   Get size of a page in bytes.

   New in version 3.12

**`setswitchinterval(interval)`**

   Set the `sys.setswitchinterval` to the given *interval*.  Defines
   a minimum interval for Android systems to prevent the system from hanging.

**`check_impl_detail(**guards)`**

   Use this check to guard CPython's implementation-specific tests or to
   run them only on the implementations guarded by the arguments.  This
   function returns `True` or `False` depending on the host platform.
   Example usage:

```python
check_impl_detail()               # Only on CPython (default).
check_impl_detail(jython=True)    # Only on Jython.
check_impl_detail(cpython=False)  # Everywhere except CPython.
```

**`set_memlimit(limit)`**

   Set the values for `max_memuse` and `real_max_memuse` for big
   memory tests.

**`record_original_stdout(stdout)`**

   Store the value from *stdout*.  It is meant to hold the stdout at the
   time the regrtest began.

**`get_original_stdout()`**

   Return the original stdout set by `record_original_stdout` or
   `sys.stdout` if it's not set.

**`args_from_interpreter_flags()`**

   Return a list of command line arguments reproducing the current settings
   in `sys.flags` and `sys.warnoptions`.

**`optim_args_from_interpreter_flags()`**

   Return a list of command line arguments reproducing the current
   optimization settings in `sys.flags`.

**`captured_stdin()`**

              captured_stdout()
              captured_stderr()

   A context managers that temporarily replaces the named stream with
   `io.StringIO` object.

   Example use with output streams:

```python
with captured_stdout() as stdout, captured_stderr() as stderr:
    print("hello")
    print("error", file=sys.stderr)
assert stdout.getvalue() == "hello\n"
assert stderr.getvalue() == "error\n"
```

   Example use with input stream:

```python
with captured_stdin() as stdin:
    stdin.write('hello\n')
    stdin.seek(0)
    # call test code that consumes from sys.stdin
    captured = input()
self.assertEqual(captured, "hello")
```

**`disable_faulthandler()`**

   A context manager that temporary disables `faulthandler`.

**`gc_collect()`**

   Force as many objects as possible to be collected.  This is needed because
   timely deallocation is not guaranteed by the garbage collector.  This means
   that `__del__` methods may be called later than expected and weakrefs
   may remain alive for longer than expected.

**`disable_gc()`**

   A context manager that disables the garbage collector on entry. On
   exit, the garbage collector is restored to its prior state.

**`swap_attr(obj, attr, new_val)`**

   Context manager to swap out an attribute with a new object.

   Usage:

```python
with swap_attr(obj, "attr", 5):
    ...
```

   This will set `obj.attr` to 5 for the duration of the `with` block,
   restoring the old value at the end of the block.  If `attr` doesn't
   exist on `obj`, it will be created and then deleted at the end of the
   block.

   The old value (or `None` if it doesn't exist) will be assigned to the
   target of the "as" clause, if there is one.

**`swap_item(obj, attr, new_val)`**

   Context manager to swap out an item with a new object.

   Usage:

```python
with swap_item(obj, "item", 5):
    ...
```

   This will set `obj["item"]` to 5 for the duration of the `with` block,
   restoring the old value at the end of the block. If `item` doesn't
   exist on `obj`, it will be created and then deleted at the end of the
   block.

   The old value (or `None` if it doesn't exist) will be assigned to the
   target of the "as" clause, if there is one.

**`flush_std_streams()`**

   Call the `flush()` method on `sys.stdout` and then on
   `sys.stderr`. It can be used to make sure that the logs order is
   consistent before writing into stderr.

   New in version 3.11

**`print_warning(msg)`**

   Print a warning into `sys.__stderr__`. Format the message as:
   `f"Warning -- {msg}"`. If *msg* is made of multiple lines, add
   `"Warning -- "` prefix to each line.

   New in version 3.9

**`wait_process(pid, *, exitcode, timeout=None)`**

   Wait until process *pid* completes and check that the process exit code is
   *exitcode*.

   Raise an `AssertionError` if the process exit code is not equal to
   *exitcode*.

   If the process runs longer than *timeout* seconds (`SHORT_TIMEOUT` by
   default), kill the process and raise an `AssertionError`. The timeout
   feature is not available on Windows.

   New in version 3.9

**`calcobjsize(fmt)`**

   Return the size of the `PyObject` whose structure members are
   defined by *fmt*. The returned value includes the size of the Python object header and alignment.

**`calcvobjsize(fmt)`**

   Return the size of the `PyVarObject` whose structure members are
   defined by *fmt*. The returned value includes the size of the Python object header and alignment.

**`checksizeof(test, o, size)`**

   For testcase *test*, assert that the `sys.getsizeof` for *o* plus the GC
   header size equals *size*.

**`anticipate_failure(condition)`**

   A decorator to conditionally mark tests with
   `unittest.expectedFailure`. Any use of this decorator should
   have an associated comment identifying the relevant tracker issue.

**`system_must_validate_cert(f)`**

   A decorator that skips the decorated test on TLS certification validation failures.

**`run_with_locale(catstr, *locales)`**

   A decorator for running a function in a different locale, correctly
   resetting it after it has finished.  *catstr* is the locale category as
   a string (for example `"LC_ALL"`).  The *locales* passed will be tried
   sequentially, and the first valid locale will be used.

**`run_with_tz(tz)`**

   A decorator for running a function in a specific timezone, correctly
   resetting it after it has finished.

**`requires_freebsd_version(*min_version)`**

   Decorator for the minimum version when running test on FreeBSD.  If the
   FreeBSD version is less than the minimum, the test is skipped.

**`requires_linux_version(*min_version)`**

   Decorator for the minimum version when running test on Linux.  If the
   Linux version is less than the minimum, the test is skipped.

**`requires_mac_version(*min_version)`**

   Decorator for the minimum version when running test on macOS.  If the
   macOS version is less than the minimum, the test is skipped.

**`requires_gil_enabled`**

   Decorator for skipping tests on the free-threaded build.  If the
   `GIL` is disabled, the test is skipped.

**`requires_IEEE_754`**

   Decorator for skipping tests on non-IEEE 754 platforms.

**`requires_zlib`**

   Decorator for skipping tests if `zlib` doesn't exist.
   Adds label "requires_zlib".

**`requires_gzip`**

   Decorator for skipping tests if `gzip` doesn't exist.
   Adds label "requires_gzip".

**`requires_bz2`**

   Decorator for skipping tests if `bz2` doesn't exist.
   Adds label "requires_bz2".

**`requires_lzma`**

   Decorator for skipping tests if `lzma` doesn't exist.
   Adds label "requires_lzma".

**`requires_resource(resource)`**

   Decorator for skipping tests if *resource* is not available.
   Adds label "requires\_\ *resource*".

**`requires_docstrings`**

   Decorator for only running the test if `HAVE_DOCSTRINGS`.

**`requires_limited_api`**

   Decorator for only running the test if `Limited C API`
   is available.

**`cpython_only`**

   Decorator for tests only applicable to CPython.
   Adds label "impl_detail_cpython".

**`impl_detail(msg=None, **guards)`**

   Decorator for invoking `check_impl_detail` on *guards*.  If that
   returns `False`, then uses *msg* as the reason for skipping the test.
   For every keyword argument *name* adds a label
   "impl_detail\_\ *name*" if its value is true or
   "impl_detail_no\_\ *name*" otherwise.

**`thread_unsafe(reason=None)`**

   Decorator for marking tests as thread-unsafe.  This test always runs in one
   thread even when invoked with `--parallel-threads`.

**`no_tracing`**

   Decorator to temporarily turn off tracing for the duration of the test.

**`refcount_test`**

   Decorator for tests which involve reference counting.  The decorator does
   not run the test if it is not run by CPython.  Any trace function is unset
   for the duration of the test to prevent unexpected refcounts caused by
   the trace function.

**`exclusive(resource)`**

   Run no other test using the machine-wide *resource* while the decorated test
   runs.
   It can decorate a test method or a `unittest.TestCase` subclass.

   Tests using different resources still run in parallel.
   A test run outside the test runner, or not in parallel, simply runs.

**`requires_exclusive(resource)`**

   Run no other test using the machine-wide *resource* until this process ends.

   For a resource which the whole test file needs, call it next to
   `requires`.

   `requires` and `requires_resource` call it themselves for the
   resources which are machine-wide, such as `'gui'` and `'audio'`, so most
   tests need neither this function nor `exclusive`.

**`bigmemtest(size, memuse, dry_run=True)`**

   Decorator for bigmem tests.

   *size* is a requested size for the test (in arbitrary, test-interpreted
   units.)  *memuse* is the number of bytes per unit for the test, or a good
   estimate of it.  For example, a test that needs two byte buffers, of 4 GiB
   each, could be decorated with `@bigmemtest(size=_4G, memuse=2)`.

   The *size* argument is normally passed to the decorated test method as an
   extra argument.  If *dry_run* is `True`, the value passed to the test
   method may be less than the requested value.  If *dry_run* is `False`, it
   means the test doesn't support dummy runs when `-M` is not specified.

   Adds label "bigmemtest".

**`bigaddrspacetest`**

   Decorator for tests that fill the address space.
   Adds label "bigaddrspacetest".

**`linked_to_musl()`**

   Return `False` if there is no evidence the interpreter was compiled with
   `musl`, otherwise return a version triple, either `(0, 0, 0)` if the
   version is unknown, or the actual version if it is known.  Intended for use
   in `skip` decorators.  `emscripten` and `wasi` are assumed to be
   compiled with `musl`; otherwise `platform.libc_ver` is checked.

**`check_syntax_error(testcase, statement, errtext='', *, lineno=None, offset=None)`**

   Test for syntax errors in *statement* by attempting to compile *statement*.
   *testcase* is the `unittest` instance for the test.  *errtext* is the
   regular expression which should match the string representation of the
   raised `SyntaxError`.  If *lineno* is not `None`, compares to
   the line of the exception.  If *offset* is not `None`, compares to
   the offset of the exception.

**`open_urlresource(url, *args, **kw)`**

   Open *url*.  If open fails, raises `TestFailed`.

**`reap_children()`**

   Call this from `unittest.TestCase.setUp`,
   `unittest.TestCase.tearDown`, or `tearDownModule()` in tests
   that start subprocesses. This will help ensure that no extra children
   (zombies) stick around to hog resources and create problems when looking
   for refleaks.

**`get_attribute(obj, name)`**

   Get an attribute, raising `unittest.SkipTest` if `AttributeError`
   is raised.

**`catch_unraisable_exception()`**

   Context manager catching unraisable exception using
   `sys.unraisablehook`.

   Storing the exception value (`cm.unraisable.exc_value`) creates a
   reference cycle. The reference cycle is broken explicitly when the context
   manager exits.

   Storing the object (`cm.unraisable.object`) can resurrect it if it is set
   to an object which is being finalized. Exiting the context manager clears
   the stored object.

   Usage:

```python
with support.catch_unraisable_exception() as cm:
    # code creating an "unraisable exception"
    ...

    # check the unraisable exception: use cm.unraisable
    ...

# cm.unraisable attribute no longer exists at this point
# (to break a reference cycle)
```

   New in version 3.8

**`load_package_tests(pkg_dir, loader, standard_tests, pattern)`**

   Generic implementation of the `unittest` `load_tests` protocol for
   use in test packages.  *pkg_dir* is the root directory of the package;
   *loader*, *standard_tests*, and *pattern* are the arguments expected by
   `load_tests`.  In simple cases, the test package's `__init__.py`
   can be the following:

```python
import os
from test.support import load_package_tests

def load_tests(*args):
    return load_package_tests(os.path.dirname(__file__), *args)
```

**`detect_api_mismatch(ref_api, other_api, *, ignore=())`**

   Returns the set of attributes, functions or methods of *ref_api* not
   found on *other_api*, except for a defined list of items to be
   ignored in this check specified in *ignore*.

   By default this skips private attributes beginning with '_' but
   includes all magic methods, i.e. those starting and ending in '__'.

   New in version 3.5

**`patch(test_instance, object_to_patch, attr_name, new_value)`**

   Override *object_to_patch.attr_name* with *new_value*.  Also add
   cleanup procedure to *test_instance* to restore *object_to_patch* for
   *attr_name*.  The *attr_name* should be a valid attribute for
   *object_to_patch*.

**`run_in_subinterp(code)`**

   Run *code* in subinterpreter.  Raise `unittest.SkipTest` if
   `tracemalloc` is enabled.

**`runInSubprocess(*, options=(), env=None, timeout=None)`**

   Decorator that runs the decorated test in a fresh interpreter subprocess, in
   isolation, so that it does not share global or interpreter state with the
   rest of the test run.  It can decorate a test method or a whole
   `unittest.TestCase` subclass.  Decorated methods must take no extra
   arguments.  A failure, error or skip in the subprocess is reported for the
   corresponding test, and individual `subtests` that fail or are skipped are reported
   individually.  A reported failure or error shows the original subprocess
   traceback as the cause of the exception.

   When a **method** is decorated, only that method runs in a subprocess; all
   fixtures (`unittest.TestCase.setUp` / `unittest.TestCase.tearDown`,
   `unittest.TestCase.setUpClass` / `unittest.TestCase.tearDownClass`
   and `setUpModule()` / `tearDownModule()`) run both in the parent process
   (as usual) and in the subprocess around the method.

   When a **class** is decorated, the whole class runs in a single subprocess,
   and `unittest.TestCase.setUpClass`,
   `unittest.TestCase.tearDownClass`, `unittest.TestCase.setUp`
   and `unittest.TestCase.tearDown` run once each in the subprocess and
   are skipped in the parent process.  A failure or skip of
   `unittest.TestCase.setUpClass` in the subprocess is reported for the
   whole class.  `setUpModule()` cannot be controlled by a class decorator,
   so it still runs in the parent process too; test it with
   `runningInSubprocess` if needed.

   The subprocess inherits the enabled resources (`-u`), memory limit
   (`-M`) and verbosity (`-v`) of the parent test run, so that
   `test.support.requires_resource`, `test.support.requires`,
   `test.support.bigmemtest` and the like behave consistently in both
   processes.

   *options* is a sequence of interpreter command line options
   to run the subprocess with,
   and *env* is a mapping of environment variables to set in it,
   on top of the inherited environment.
   A value of `None` in *env* unsets the variable.
   Note that `-E` and `-I` make the subprocess ignore
   the `PYTHON*` environment variables, including `PYTHONPATH`.

   *timeout* is the number of seconds to wait for the subprocess;
   the test is reported as an error if it does not complete in time.
   By default there is no timeout,
   and a hung test is left to the timeout of the test runner.

   The test is skipped on platforms without subprocess support.

**`runningInSubprocess`**

   `True` while the code runs in the isolated subprocess spawned by
   `runInSubprocess`, and `False` otherwise (including in the parent
   process and in a normal, non-isolated test run).  Fixtures such as
   `unittest.TestCase.setUp`, `unittest.TestCase.tearDown`,
   `unittest.TestCase.setUpClass`, `unittest.TestCase.tearDownClass`,
   `setUpModule()` and `tearDownModule()` can test it to choose which code
   to run in the subprocess.

**`check_free_after_iterating(test, iter, cls, args=())`**

   Assert instances of *cls* are deallocated after iterating.

**`missing_compiler_executable(cmd_names=[])`**

   Check for the existence of the compiler executables whose names are listed
   in *cmd_names* or all the compiler executables when *cmd_names* is empty
   and return the first missing executable or `None` when none is found
   missing.

**`check__all__(test_case, module, name_of_module=None, extra=(), not_exported=())`**

   Assert that the `__all__` variable of *module* contains all public names.

   The module's public names (its API) are detected automatically
   based on whether they match the public name convention and were defined in
   *module*.

   The *name_of_module* argument can specify (as a string or tuple thereof) what
   module(s) an API could be defined in order to be detected as a public
   API. One case for this is when *module* imports part of its public API from
   other modules, possibly a C backend (like `csv` and its `_csv`).

   The *extra* argument can be a set of names that wouldn't otherwise be automatically
   detected as "public", like objects without a proper `definition.__module__`
   attribute. If provided, it will be added to the automatically detected ones.

   The *not_exported* argument can be a set of names that must not be treated
   as part of the public API even though their names indicate otherwise.

   Example use:

```python
import bar
import foo
import unittest
from test import support

class MiscTestCase(unittest.TestCase):
    def test__all__(self):
        support.check__all__(self, foo)

class OtherTestCase(unittest.TestCase):
    def test__all__(self):
        extra = {'BAR_CONST', 'FOO_CONST'}
        not_exported = {'baz'}  # Undocumented name.
        # bar imports part of its API from _bar.
        support.check__all__(self, bar, ('bar', '_bar'),
                             extra=extra, not_exported=not_exported)
```

   New in version 3.6

**`check_deprecated_module_attributes(test_case, module, *names, remove)`**

   Assert that accessing each attribute in *names* on *module* emits a
   `DeprecationWarning` naming the attribute and the Python version
   *remove*, given as a `(major, minor)` tuple, in which it will be removed.

**`skip_if_broken_multiprocessing_synchronize()`**

   Skip tests if the `multiprocessing.synchronize` module is missing, if
   there is no available semaphore implementation, or if creating a lock raises
   an `OSError`.

   New in version 3.10

**`check_disallow_instantiation(test_case, tp, *args, **kwds)`**

   Assert that type *tp* cannot be instantiated using *args* and *kwds*.

   New in version 3.10

**`adjust_int_max_str_digits(max_digits)`**

   This function returns a context manager that will change the global
   `sys.set_int_max_str_digits` setting for the duration of the
   context to allow execution of test code that needs a different limit
   on the number of digits when converting between an integer and string.

   New in version 3.11

The `test.support` module defines the following classes:

**`SuppressCrashReport()`**

   A context manager used to try to prevent crash dialog popups on tests that
   are expected to crash a subprocess.

   On Windows, it disables Windows Error Reporting dialogs using
   [SetErrorMode](https://msdn.microsoft.com/en-us/library/windows/desktop/ms680621.aspx).

   On UNIX, `resource.setrlimit` is used to set
   `resource.RLIMIT_CORE`'s soft limit to 0 to prevent coredump file
   creation.

   On both platforms, the old value is restored by `object.__exit__`.

**`SaveSignals()`**

   Class to save and restore signal handlers registered by the Python signal
   handler.

   **`save(self)`**

      Save the signal handlers to a dictionary mapping signal numbers to the
      current signal handler.

   **`restore(self)`**

      Set the signal numbers from the `save` dictionary to the saved
      handler.

**`Matcher()`**

   **`matches(self, d, **kwargs)`**

      Try to match a single dict with the supplied arguments.

   **`match_value(self, k, dv, v)`**

      Try to match a single stored value (*dv*) with a supplied value (*v*).

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
