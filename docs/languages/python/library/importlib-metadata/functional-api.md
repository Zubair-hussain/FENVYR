# importlib.metadata -- Accessing package metadata: Functional API

This package provides the following functionality via its public API.

### Entry points

**`entry_points(**select_params)`**

   Returns a `EntryPoints` instance describing entry points for the
   current environment. Any given keyword parameters are passed to the
   `select` method for comparison to the attributes of
   the individual entry point definitions.

   Note: to query for entry points based on `EntryPoint.dist` attribute,
   use `Distribution.entry_points` instead (as different `Distribution`
   instances do not currently compare equal, even if they have the same attributes)

**`EntryPoints`**

   Details of a collection of installed entry points.

   Also provides a `.groups` attribute that reports all identified entry
   point groups, and a `.names` attribute that reports all identified entry
   point names.

**`EntryPoint`**

   Details of an installed entry point.

   Each `EntryPoint` instance has `.name`, `.group`, and `.value`
   attributes and a `.load()` method to resolve the value. There are also
   `.module`, `.attr`, and `.extras` attributes for getting the
   components of the `.value` attribute, and `.dist` for obtaining
   information regarding the distribution package that provides the entry point.

Query all entry points:

```python
>>> eps = entry_points()  # doctest: +SKIP
```

The `entry_points` function returns a `EntryPoints` object,
a collection of all `EntryPoint` objects with `names` and `groups`
attributes for convenience:

```python
>>> sorted(eps.groups)  # doctest: +SKIP
['console_scripts', 'distutils.commands', 'distutils.setup_keywords', 'egg_info.writers', 'setuptools.installation']
```

`EntryPoints` has a `select` method to select entry points
matching specific properties. Select entry points in the
`console_scripts` group:

```python
>>> scripts = eps.select(group='console_scripts')  # doctest: +SKIP
```

Equivalently, since `entry_points` passes keyword arguments
through to select:

```python
>>> scripts = entry_points(group='console_scripts')  # doctest: +SKIP
```

Pick out a specific script named "wheel" (found in the wheel project):

```python
>>> 'wheel' in scripts.names  # doctest: +SKIP
True
>>> wheel = scripts['wheel']  # doctest: +SKIP
```

Equivalently, query for that entry point during selection:

```python
>>> (wheel,) = entry_points(group='console_scripts', name='wheel')  # doctest: +SKIP
>>> (wheel,) = entry_points().select(group='console_scripts', name='wheel')  # doctest: +SKIP
```

Inspect the resolved entry point:

```python
>>> wheel  # doctest: +SKIP
EntryPoint(name='wheel', value='wheel.cli:main', group='console_scripts')
>>> wheel.module  # doctest: +SKIP
'wheel.cli'
>>> wheel.attr  # doctest: +SKIP
'main'
>>> wheel.extras  # doctest: +SKIP
[]
>>> main = wheel.load()  # doctest: +SKIP
>>> main  # doctest: +SKIP
<function main at 0x103528488>
```

The `group` and `name` are arbitrary values defined by the package author
and usually a client will wish to resolve all entry points for a particular
group. Read [the setuptools docs](https://setuptools.pypa.io/en/latest/userguide/entry_point.html)
for more information on entry points, their definition, and usage.

Changed in version 3.12
   The "selectable" entry points were introduced in `importlib_metadata`
   3.6 and Python 3.10. Prior to those changes, `entry_points` accepted
   no parameters and always returned a dictionary of entry points, keyed
   by group. With `importlib_metadata` 5.0 and Python 3.12,
   `entry_points` always returns an `EntryPoints` object. See
   `backports.entry_points_selectable`
   for compatibility options.

Changed in version 3.13
   `EntryPoint` objects no longer present a tuple-like interface
   (`object.__getitem__`).

### Distribution metadata

**`metadata(distribution_name)`**

   Return the distribution metadata corresponding to the named
   distribution package as a `PackageMetadata` instance.

   Raises `PackageNotFoundError` if the named distribution
   package is not installed in the current Python environment.

   Raises `MetadataNotFound` if a distribution package is
   present but no METADATA file is present.

**`PackageMetadata`**

   A concrete implementation of the
   [PackageMetadata protocol](https://importlib-metadata.readthedocs.io/en/latest/api.html#importlib_metadata.PackageMetadata).

   In addition to providing the defined protocol methods and attributes, subscripting
   the instance is equivalent to calling the `get` method.

Every [Distribution Package](https://packaging.python.org/en/latest/glossary/#term-Distribution-Package)
includes some metadata, which you can extract using the `metadata` function:

```python
>>> wheel_metadata = metadata('wheel')  # doctest: +SKIP
```

The keys of the returned data structure name the metadata keywords, and
the values are returned unparsed from the distribution metadata:

```python
>>> wheel_metadata['Requires-Python']  # doctest: +SKIP
'>=2.7, !=3.0.*, !=3.1.*, !=3.2.*, !=3.3.*'
```

`PackageMetadata` also presents a `json` attribute that returns
all the metadata in a JSON-compatible form per `566`:

```python
>>> wheel_metadata.json['requires_python']
'>=2.7, !=3.0.*, !=3.1.*, !=3.2.*, !=3.3.*'
```

The full set of available metadata is not described here.
See the PyPA [Core metadata specification](https://packaging.python.org/en/latest/specifications/core-metadata/#core-metadata) for additional details.

Changed in version 3.15
   Previously and incidentally, if a METADATA file was missing from a distribution, an
   empty `PackageMetadata` would be returned, indistinguishable from
   an empty METADATA file. Now, a missing METADATA file triggers a
   `MetadataNotFound` exception.

Changed in version 3.10
   The `Description` is now included in the metadata when presented
   through the payload. Line continuation characters have been removed.

   The `json` attribute was added.

### Distribution versions

**`version(distribution_name)`**

   Return the installed distribution package
   [version](https://packaging.python.org/en/latest/specifications/core-metadata/#version)
   for the named distribution package.

   Raises `PackageNotFoundError` if the named distribution
   package is not installed in the current Python environment.

The `version` function is the quickest way to get a
[Distribution Package](https://packaging.python.org/en/latest/glossary/#term-Distribution-Package)'s version
number, as a string:

```python
>>> version('wheel')  # doctest: +SKIP
'0.32.3'
```

### Distribution files

**`files(distribution_name)`**

   Return the full set of files contained within the named
   distribution package as `PackagePath` instances.

   Raises `PackageNotFoundError` if the named distribution
   package is not installed in the current Python environment.

   Returns `None` if the distribution is found but the installation
   database records reporting the files associated with the distribution package
   are missing.

**`PackagePath`**

    A `pathlib.PurePath` derived object with additional `dist`,
    `size`, and `hash` properties corresponding to the distribution
    package's installation metadata for that file, also:

    **`locate()`**

       If possible, return the concrete `SimplePath` allowing to access data,
       or raise a `NotImplementedError` otherwise.

**`SimplePath`**

    A protocol representing a minimal subset of `pathlib.Path` that allows to
    check if it `exists()`, to traverse using `joinpath()` and `parent`,
    and to retrieve data using `read_text()` and `read_bytes()`.

The `files` function takes a
[Distribution Package](https://packaging.python.org/en/latest/glossary/#term-Distribution-Package)
name and returns all of the files installed by this distribution. For example:

```python
>>> util = [p for p in files('wheel') if 'util.py' in str(p)][0]  # doctest: +SKIP
>>> util  # doctest: +SKIP
PackagePath('wheel/util.py')
>>> util.size  # doctest: +SKIP
859
>>> util.dist  # doctest: +SKIP
<importlib.metadata._hooks.PathDistribution object at 0x101e0cef0>
>>> util.hash  # doctest: +SKIP
<FileHash mode: sha256 value: bYkw5oMccfazVCoYQwKkkemoVyMAFoR34mmKBx8R1NI>
```

Once you have the file, you can also read its contents:

```python
>>> print(util.read_text())  # doctest: +SKIP
import base64
import sys
...
def as_bytes(s):
    if isinstance(s, text_type):
        return s.encode('utf-8')
    return s
```

You can also use the `locate` method to get the absolute
path to the file:

```python
>>> util.locate()  # doctest: +SKIP
PosixPath('/home/gustav/example/lib/site-packages/wheel/util.py')
```

In the case where the metadata file listing files
(`RECORD` or `SOURCES.txt`) is missing, `files` will
return `None`. The caller may wish to wrap calls to
`files` in [always_iterable](https://more-itertools.readthedocs.io/en/stable/api.html#more_itertools.always_iterable)
or otherwise guard against this condition if the target
distribution is not known to have the metadata present.

### Distribution requirements

**`requires(distribution_name)`**

   Return the declared dependency specifiers for the named
   distribution package.

   Raises `PackageNotFoundError` if the named distribution
   package is not installed in the current Python environment.

To get the full set of requirements for a [Distribution Package](https://packaging.python.org/en/latest/glossary/#term-Distribution-Package),
use the `requires`
function:

```python
>>> requires('wheel')  # doctest: +SKIP
["pytest (>=3.0.0) ; extra == 'test'", "pytest-cov ; extra == 'test'"]
```

### Mapping import to distribution packages

**`packages_distributions()`**

   Return a mapping from the top level module and import package
   names found via `sys.meta_path` to the names of the distribution
   packages (if any) that provide the corresponding files.

   To allow for namespace packages (which may have members provided by
   multiple distribution packages), each top level import name maps to a
   list of distribution names rather than mapping directly to a single name.

A convenience method to resolve the [Distribution Package](https://packaging.python.org/en/latest/glossary/#term-Distribution-Package)
name (or names, in the case of a namespace package)
that provide each importable top-level
Python module or [Import Package](https://packaging.python.org/en/latest/glossary/#term-Import-Package):

```python
>>> packages_distributions()
{'importlib_metadata': ['importlib-metadata'], 'yaml': ['PyYAML'], 'jaraco': ['jaraco.classes', 'jaraco.functools'], ...}
```

Some editable installs, [do not supply top-level names](https://github.com/pypa/packaging-problems/issues/609), and thus this
function is not reliable with such installs.

New in version 3.10

---
Source: Python documentation, https://docs.python.org/3/library/importlib.metadata.html. Licence: PSF License 2, examples 0BSD.
