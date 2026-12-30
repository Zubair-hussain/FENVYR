# platform ---  Access to underlying platform's identifying data: Cross platform

**`architecture(executable=sys.executable, bits='', linkage='')`**

   Queries the given executable (defaults to the Python interpreter binary) for
   various architecture information.

   Returns a tuple `(bits, linkage)` which contain information about the bit
   architecture and the linkage format used for the executable. Both values are
   returned as strings.

   Values that cannot be determined are returned as given by the parameter presets.
   If bits is given as `''`, the `sizeof(pointer)` (or
   `sizeof(long)` on Python version < 1.5.2) is used as indicator for the
   supported pointer size.

   The function relies on the system's `file` command to do the actual work.
   This is available on most if not all Unix  platforms and some non-Unix platforms
   and then only if the executable points to the Python interpreter.  Reasonable
   defaults are used when the above needs are not met.

   **Note:**

      On macOS (and perhaps other platforms), executable files may be
      universal files containing multiple architectures.

      To get at the "64-bitness" of the current interpreter, it is more
      reliable to query the `sys.maxsize` attribute:

```python
is_64bits = sys.maxsize > 2**32
```

**`machine()`**

   Returns the machine type, e.g. `'AMD64'`. An empty string is returned if the
   value cannot be determined.

   The output is platform-dependent and may differ in casing and naming conventions.

**`node()`**

   Returns the computer's network name (may not be fully qualified!). An empty
   string is returned if the value cannot be determined.

**`platform(aliased=False, terse=False)`**

   Returns a single string identifying the underlying platform with as much useful
   information as possible.

   The output is intended to be *human readable* rather than machine parseable. It
   may look different on different platforms and this is intended.

   If *aliased* is true, the function will use aliases for various platforms that
   report system names which differ from their common names, for example SunOS will
   be reported as Solaris.  The `system_alias` function is used to implement
   this.

   Setting *terse* to true causes the function to return only the absolute minimum
   information needed to identify the platform.

   Changed in version 3.8
      On macOS, the function now uses `mac_ver`, if it returns a
      non-empty release string, to get the macOS version rather than the darwin
      version.

**`processor()`**

   Returns the (real) processor name, e.g. `'amdk6'`.

   An empty string is returned if the value cannot be determined. Note that many
   platforms do not provide this information or simply return the same value as for
   `machine`.  NetBSD does this.

**`python_build()`**

   Returns a tuple `(buildno, builddate)` stating the Python build number and
   date as strings.

**`python_compiler()`**

   Returns a string identifying the compiler used for compiling Python.

**`python_branch()`**

   Returns a string identifying the Python implementation SCM branch.

**`python_implementation()`**

   Returns a string identifying the Python implementation. Possible return values
   are: 'CPython', 'IronPython', 'Jython', 'PyPy'.

**`python_revision()`**

   Returns a string identifying the Python implementation SCM revision.

**`python_version()`**

   Returns the Python version as string `'major.minor.patchlevel'`.

   Note that unlike the Python `sys.version`, the returned value will always
   include the patchlevel (it defaults to 0).

**`python_version_tuple()`**

   Returns the Python version as tuple `(major, minor, patchlevel)` of strings.

   Note that unlike the Python `sys.version`, the returned value will always
   include the patchlevel (it defaults to `'0'`).

**`release()`**

   Returns the system's release, e.g. `'2.2.0'` or `'NT'`. An empty string is
   returned if the value cannot be determined.

   On iOS and Android, this is the user-facing OS release. To obtain the
   Darwin or Linux kernel release, use `os.uname`.

**`system()`**

   Returns the system/OS name, such as `'Linux'`, `'Darwin'`, `'Java'`,
   `'Windows'`. An empty string is returned if the value cannot be determined.

   On iOS and Android, this returns the user-facing OS name (i.e, `'iOS`,
   `'iPadOS'` or `'Android'`). To obtain the kernel name (`'Darwin'` or
   `'Linux'`), use `os.uname`.

**`system_alias(system, release, version)`**

   Returns `(system, release, version)` aliased to common marketing names used
   for some systems.  It also does some reordering of the information in some cases
   where it would otherwise cause confusion.

**`version()`**

   Returns the system's release version, e.g. `'#3 on degas'`. An empty string is
   returned if the value cannot be determined.

**`uname()`**

   Fairly portable uname interface. Returns a `collections.namedtuple`
   containing six attributes: `system`, `node`, `release`,
   `version`, `machine`, and `processor`.

   `processor` is resolved late, on demand.

   Note: the first two attribute names differ from the names presented by
   `os.uname`, where they are named `sysname` and
   `nodename`.

   Entries which cannot be determined are set to `''`.

   Changed in version 3.3
      Result changed from a tuple to a `collections.namedtuple`.

   Changed in version 3.9
      `processor` is resolved late instead of immediately.

**`invalidate_caches()`**

   Clear out the internal cache of information, such as the `uname`.
   This is typically useful when the platform's `node` is changed
   by an external process and one needs to retrieve the updated value.

   New in version 3.14

---
Source: Python documentation, https://docs.python.org/3/library/platform.html. Licence: PSF License 2, examples 0BSD.
