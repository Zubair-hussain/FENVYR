# test --- Regression tests package for Python: test.support.os_helper --- Utilities for os tests

**`test.support.os_helper`**

The `test.support.os_helper` module provides support for os tests.

New in version 3.10

**`FS_NONASCII`**

   A non-ASCII character encodable by `os.fsencode`.

**`SAVEDCWD`**

   Set to `os.getcwd`.

**`TESTFN`**

   Set to a name that is safe to use as the name of a temporary file.  Any
   temporary file that is created should be closed and unlinked (removed).

**`TESTFN_NONASCII`**

   Set to a filename containing the `FS_NONASCII` character, if it exists.
   This guarantees that if the filename exists, it can be encoded and decoded
   with the default filesystem encoding. This allows tests that require a
   non-ASCII filename to be easily skipped on platforms where they can't work.

**`TESTFN_UNENCODABLE`**

   Set to a filename (str type) that should not be able to be encoded by file
   system encoding in strict mode.  It may be `None` if it's not possible to
   generate such a filename.

**`TESTFN_UNDECODABLE`**

   Set to a filename (bytes type) that should not be able to be decoded by
   file system encoding in strict mode.  It may be `None` if it's not
   possible to generate such a filename.

**`TESTFN_UNICODE`**

    Set to a non-ASCII name for a temporary file.

**`EnvironmentVarGuard()`**

   Class used to temporarily set or unset environment variables.  Instances can
   be used as a context manager and have a complete dictionary interface for
   querying/modifying the underlying `os.environ`. After exit from the
   context manager all changes to environment variables done through this
   instance will be rolled back.

   Changed in version 3.1
      Added dictionary interface.

**`FakePath(path)`**

   Simple `path-like object`.  It implements the
   `os.PathLike.__fspath__`
   method which just returns the *path* argument.  If *path* is an exception,
   it will be raised in `__fspath__`.

**`EnvironmentVarGuard.set(envvar, value)`**

   Temporarily set the environment variable `envvar` to the value of
   `value`.

**`EnvironmentVarGuard.unset(envvar, *others)`**

   Temporarily unset one or more environment variables.

   Changed in version 3.14
      More than one environment variable can be unset.

**`can_symlink()`**

   Return `True` if the OS supports symbolic links, `False`
   otherwise.

**`can_xattr()`**

   Return `True` if the OS supports xattr, `False`
   otherwise.

**`change_cwd(path, quiet=False)`**

   A context manager that temporarily changes the current working
   directory to *path* and yields the directory.

   If *quiet* is `False`, the context manager raises an exception
   on error.  Otherwise, it issues only a warning and keeps the current
   working directory the same.

**`create_empty_file(filename)`**

   Create an empty file with *filename*.  If it already exists, truncate it.

**`fd_count()`**

   Count the number of open file descriptors.

**`fs_is_case_insensitive(directory)`**

   Return `True` if the file system for *directory* is case-insensitive.

**`make_bad_fd()`**

   Create an invalid file descriptor by opening and closing a temporary file,
   and returning its descriptor.

**`rmdir(filename)`**

   Call `os.rmdir` on *filename*.  On Windows platforms, this is
   wrapped with a wait loop that checks for the existence of the file,
   which is needed due to antivirus programs that can hold files open and prevent
   deletion.

**`rmtree(path)`**

   Call `shutil.rmtree` on *path* or call `os.lstat` and
   `os.rmdir` to remove a path and its contents.  As with `rmdir`,
   on Windows platforms
   this is wrapped with a wait loop that checks for the existence of the files.

**`skip_unless_symlink`**

   A decorator for running tests that require support for symbolic links.

**`skip_unless_xattr`**

   A decorator for running tests that require support for xattr.

**`temp_cwd(name='tempcwd', quiet=False)`**

   A context manager that temporarily creates a new directory and
   changes the current working directory (CWD).

   The context manager creates a temporary directory in the current
   directory with name *name* before temporarily changing the current
   working directory.  If *name* is `None`, the temporary directory is
   created using `tempfile.mkdtemp`.

   If *quiet* is `False` and it is not possible to create or change
   the CWD, an error is raised.  Otherwise, only a warning is raised
   and the original CWD is used.

**`temp_dir(path=None, quiet=False)`**

   A context manager that creates a temporary directory at *path* and
   yields the directory.

   If *path* is `None`, the temporary directory is created using
   `tempfile.mkdtemp`.  If *quiet* is `False`, the context manager
   raises an exception on error.  Otherwise, if *path* is specified and
   cannot be created, only a warning is issued.

**`temp_umask(umask)`**

   A context manager that temporarily sets the process umask.

**`unlink(filename)`**

   Call `os.unlink` on *filename*.  As with `rmdir`,
   on Windows platforms, this is
   wrapped with a wait loop that checks for the existence of the file.

**`with_source_date_epoch(*, epoch=123456789)`**

   A decorator for running tests with the `SOURCE_DATE_EPOCH`
   environment variable set to *epoch*.

**`without_source_date_epoch`**

   A decorator for running tests with the `SOURCE_DATE_EPOCH`
   environment variable unset.

**`SourceDateEpochTestMeta`**

   Metaclass wrapping all test methods of the class with
   `with_source_date_epoch` if the *source_date_epoch* keyword class
   argument is true, or with `without_source_date_epoch` otherwise.
   For example:

```python
class TestsWithSourceEpoch(Tests,
                           metaclass=SourceDateEpochTestMeta,
                           source_date_epoch=True):
    pass
```

---
Source: Python documentation, https://docs.python.org/3/library/test.html. Licence: PSF License 2, examples 0BSD.
