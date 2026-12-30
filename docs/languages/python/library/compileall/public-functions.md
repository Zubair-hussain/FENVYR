# compileall --- Byte-compile Python libraries: Public functions

**`compile_dir(dir, maxlevels=sys.getrecursionlimit(), ddir=None, force=False, rx=None, quiet=0, legacy=False, optimize=-1, workers=1, invalidation_mode=None, *, stripdir=None, prependdir=None, limit_sl_dest=None, hardlink_dupes=False)`**

   Recursively descend the directory tree named by *dir*, compiling all `.py`
   files along the way. Return a true value if all the files compiled successfully,
   and a false value otherwise.

   The *maxlevels* parameter is used to limit the depth of the recursion; it
   defaults to `sys.getrecursionlimit()`.

   If *ddir* is given, it is prepended to the path to each file being compiled
   for use in compilation time tracebacks, and is also compiled in to the
   byte-code file, where it will be used in tracebacks and other messages in
   cases where the source file does not exist at the time the byte-code file is
   executed.

   If *force* is true, modules are re-compiled even if the byte-code files are
   up to date.

   If *rx* is given, its `search` method is called on the complete path to each
   file considered for compilation, and if it returns a true value, the file
   is skipped. This can be used to exclude files matching a regular expression,
   given as a `re.Pattern` object.

   If *quiet* is `False` or `0` (the default), the filenames and other
   information are printed to standard out. Set to `1`, only errors are
   printed. Set to `2`, all output is suppressed.

   If *legacy* is true, byte-code files are written to their legacy locations
   and names, which may overwrite byte-code files created by another version of
   Python.  The default is to write files to their `3147` locations and
   names, which allows byte-code files from multiple versions of Python to
   coexist.

   *optimize* specifies the optimization level for the compiler.  It is passed to
   the built-in `compile` function. Accepts also a sequence of optimization
   levels which lead to multiple compilations of one `.py` file in one call.

   The argument *workers* specifies how many workers are used to
   compile files in parallel. The default is to not use multiple workers.
   If the platform can't use multiple workers and *workers* argument is given,
   then sequential compilation will be used as a fallback.  If *workers*
   is 0, the number of cores in the system is used.  If *workers* is
   lower than `0`, a `ValueError` will be raised.

   *invalidation_mode* should be a member of the
   `py_compile.PycInvalidationMode` enum and controls how the generated
   pycs are invalidated at runtime.
   An existing byte-code file that is up to date is not recompiled even if it uses
   a different invalidation mode; pass *force* to regenerate it.

   The *stripdir*, *prependdir* and *limit_sl_dest* arguments correspond to
   the `-s`, `-p` and `-e` options described above.
   They may be specified as `str` or `os.PathLike`.

   If *hardlink_dupes* is true and two `.pyc` files with different optimization
   level have the same content, use hard links to consolidate duplicate files.

   Changed in version 3.2
      Added the *legacy* and *optimize* parameter.

   Changed in version 3.5
      Added the *workers* parameter.

   Changed in version 3.5
      *quiet* parameter was changed to a multilevel value.

   Changed in version 3.5
      The *legacy* parameter only writes out `.pyc` files, not `.pyo` files
      no matter what the value of *optimize* is.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.7
      The *invalidation_mode* parameter was added.

   Changed in version 3.7.2
      The *invalidation_mode* parameter's default value is updated to `None`.

   Changed in version 3.8
      Setting *workers* to 0 now chooses the optimal number of cores.

   Changed in version 3.9
      Added *stripdir*, *prependdir*, *limit_sl_dest* and *hardlink_dupes* arguments.
      Default value of *maxlevels* was changed from `10` to `sys.getrecursionlimit()`

   Changed in version 3.16
      Up-to-date hash-based byte-code files are no longer recompiled, and
      timestamp-based files are now also checked against the source size.

**`compile_file(fullname, ddir=None, force=False, rx=None, quiet=0, legacy=False, optimize=-1, invalidation_mode=None, *, stripdir=None, prependdir=None, limit_sl_dest=None, hardlink_dupes=False)`**

   Compile the file with path *fullname*. Return a true value if the file
   compiled successfully, and a false value otherwise.

   If *ddir* is given, it is prepended to the path to the file being compiled
   for use in compilation time tracebacks, and is also compiled in to the
   byte-code file, where it will be used in tracebacks and other messages in
   cases where the source file does not exist at the time the byte-code file is
   executed.

   If *rx* is given, its `search` method is passed the full path name to the
   file being compiled, and if it returns a true value, the file is not
   compiled and `True` is returned. This can be used to exclude files matching
   a regular expression, given as a `re.Pattern` object.

   If *quiet* is `False` or `0` (the default), the filenames and other
   information are printed to standard out. Set to `1`, only errors are
   printed. Set to `2`, all output is suppressed.

   If *legacy* is true, byte-code files are written to their legacy locations
   and names, which may overwrite byte-code files created by another version of
   Python.  The default is to write files to their `3147` locations and
   names, which allows byte-code files from multiple versions of Python to
   coexist.

   *optimize* specifies the optimization level for the compiler.  It is passed to
   the built-in `compile` function. Accepts also a sequence of optimization
   levels which lead to multiple compilations of one `.py` file in one call.

   *invalidation_mode* should be a member of the
   `py_compile.PycInvalidationMode` enum and controls how the generated
   pycs are invalidated at runtime.
   An existing byte-code file that is up to date is not recompiled even if it uses
   a different invalidation mode; pass *force* to regenerate it.

   The *stripdir*, *prependdir* and *limit_sl_dest* arguments correspond to
   the `-s`, `-p` and `-e` options described above.
   They may be specified as `str` or `os.PathLike`.

   If *hardlink_dupes* is true and two `.pyc` files with different optimization
   level have the same content, use hard links to consolidate duplicate files.

   New in version 3.2

   Changed in version 3.5
      *quiet* parameter was changed to a multilevel value.

   Changed in version 3.5
      The *legacy* parameter only writes out `.pyc` files, not `.pyo` files
      no matter what the value of *optimize* is.

   Changed in version 3.7
      The *invalidation_mode* parameter was added.

   Changed in version 3.7.2
      The *invalidation_mode* parameter's default value is updated to `None`.

   Changed in version 3.9
      Added *stripdir*, *prependdir*, *limit_sl_dest* and *hardlink_dupes* arguments.

   Changed in version 3.16
      Up-to-date hash-based byte-code files are no longer recompiled, and
      timestamp-based files are now also checked against the source size.

**`compile_path(skip_curdir=True, maxlevels=0, force=False, quiet=0, legacy=False, optimize=-1, invalidation_mode=None)`**

   Byte-compile all the `.py` files found along `sys.path`. Return a
   true value if all the files compiled successfully, and a false value otherwise.

   If *skip_curdir* is true (the default), the current directory is not included
   in the search.  All other parameters are passed to the `compile_dir`
   function.  Note that unlike the other compile functions, `maxlevels`
   defaults to `0`.

   Changed in version 3.2
      Added the *legacy* and *optimize* parameter.

   Changed in version 3.5
      *quiet* parameter was changed to a multilevel value.

   Changed in version 3.5
      The *legacy* parameter only writes out `.pyc` files, not `.pyo` files
      no matter what the value of *optimize* is.

   Changed in version 3.7
      The *invalidation_mode* parameter was added.

   Changed in version 3.7.2
      The *invalidation_mode* parameter's default value is updated to `None`.

To force a recompile of all the `.py` files in the `Lib/`
subdirectory and all its subdirectories:

```python
import compileall

compileall.compile_dir('Lib/', force=True)

# Perform same compilation, excluding files in .svn directories.
import re
compileall.compile_dir('Lib/', rx=re.compile(r'[/\\][.]svn'), force=True)

# pathlib.Path objects can also be used.
import pathlib
compileall.compile_dir(pathlib.Path('Lib/'), force=True)
```

**See also:**

   Module `py_compile`
      Byte-compile a single source file.

---
Source: Python documentation, https://docs.python.org/3/library/compileall.html. Licence: PSF License 2, examples 0BSD.
