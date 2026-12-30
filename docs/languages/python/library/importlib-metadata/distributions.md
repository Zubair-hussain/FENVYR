# importlib.metadata -- Accessing package metadata: Distributions

While the module level API described above is the most common and convenient usage,
all that information is accessible from the `Distribution` class.
`Distribution` is an abstract object that represents the metadata for
a Python [Distribution Package](https://packaging.python.org/en/latest/glossary/#term-Distribution-Package).
Get the concrete `Distribution` subclass instance for an installed
distribution package by calling the `distribution` function:

```python
>>> from importlib.metadata import distribution  # doctest: +SKIP
>>> dist = distribution('wheel')  # doctest: +SKIP
>>> type(dist)  # doctest: +SKIP
<class 'importlib.metadata.PathDistribution'>
```

**`distribution(distribution_name)`**

   Return a `Distribution` instance describing the named
   distribution package.

   Raises `PackageNotFoundError` if the named distribution
   package is not installed in the current Python environment.

Thus, an alternative way to get e.g. the version number is through the
`Distribution.version` attribute:

```python
>>> dist.version  # doctest: +SKIP
'0.32.3'
```

The same applies for `entry_points` and `files`.

**`Distribution`**

   Details of an installed distribution package.

   Note: different `Distribution` instances do not currently compare
   equal, even if they relate to the same installed distribution and
   accordingly have the same attributes.

   **`at(path)`**

   **`from_name(name)`**

      Return a `Distribution` instance at the given path or
      with the given name.

   **`discover(*, context=None, **kwargs)`**

      Returns an iterable of `Distribution` instances for all packages
      (see distribution-discovery_).

      The optional argument *context* is a `DistributionFinder.Context`
      instance, used to modify the search for distributions. Alternatively,
      *kwargs* may contain keyword arguments for constructing a new
      `DistributionFinder.Context`.

   **`metadata`**

      :type: PackageMetadata

      Raises `MetadataNotFound` if the METADATA file is not present in
      the distribution.

      There are all kinds of additional metadata available on `Distribution`
      instances as a `PackageMetadata` instance:

```python
>>> dist.metadata['Requires-Python']  # doctest: +SKIP
'>=2.7, !=3.0.*, !=3.1.*, !=3.2.*, !=3.3.*'
>>> dist.metadata['License']  # doctest: +SKIP
'MIT'
```

      The full set of available metadata is not described here.
      See the PyPA [Core metadata specification](https://packaging.python.org/en/latest/specifications/core-metadata/#core-metadata) for additional details.

   **`name`**

      :type: str

   **`requires`**

      :type: list[str]

   **`version`**

      :type: str

      A few metadata fields are also available as shortcut properties.

      New in version 3.10

         The `name` shortcut was added.

   **`origin`**

      For editable packages, an `origin` property may present `610`
      metadata (for non-editable packages, `origin` is `None`):

```python
>>> dist.origin.url
'file:///path/to/wheel-0.32.3.editable-py3-none-any.whl'
```

      The `origin` object follows the [Direct URL Data Structure](https://packaging.python.org/en/latest/specifications/direct-url-data-structure/).

      New in version 3.13

   **`entry_points`**

      :type: EntryPoints

      The entry points provided by this distribution package.

   **`files`**

      :type: list[PackagePath] | None

      All files contained in this distribution package.
      Like `files`, this returns `None` if there are no records.

   The following two abstract methods need to be implemented when implementing-custom-providers_:

   **`locate_file(path)`**

      Like `PackagePath.locate`, return a `SimplePath` for the given path.
      Takes a `os.PathLike` or a `str`.

   **`read_text(filename)`**

      A shortcut for `distribution.locate_file(filename).read_text()`.

---
Source: Python documentation, https://docs.python.org/3/library/importlib.metadata.html. Licence: PSF License 2, examples 0BSD.
