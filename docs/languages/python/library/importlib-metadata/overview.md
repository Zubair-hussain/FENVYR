# importlib.metadata -- Accessing package metadata: Overview

Let's say you wanted to get the version string for a
[Distribution Package](https://packaging.python.org/en/latest/glossary/#term-Distribution-Package) you've installed
using `pip`. We start by creating a virtual environment and installing
something into it:

```shell-session
$ python -m venv example
$ source example/bin/activate
(example) $ python -m pip install wheel
```

You can get the version string for `wheel` by running the following:

```python
(example) $ python
>>> from importlib.metadata import version  # doctest: +SKIP
>>> version('wheel')  # doctest: +SKIP
'0.32.3'
```

You can also get a collection of entry points selectable by properties of the EntryPoint (typically 'group' or 'name'), such as
`console_scripts`, `distutils.commands` and others. Each group contains a
collection of `EntryPoint` objects.

You can get the `metadata for a distribution`:

```python
>>> from importlib.metadata import metadata  # doctest: +SKIP
>>> list(metadata('wheel'))  # doctest: +SKIP
['Metadata-Version', 'Name', 'Version', 'Summary', 'Home-page', 'Author', 'Author-email', 'Maintainer', 'Maintainer-email', 'License', 'Project-URL', 'Project-URL', 'Project-URL', 'Keywords', 'Platform', 'Classifier', 'Classifier', 'Classifier', 'Classifier', 'Classifier', 'Classifier', 'Classifier', 'Classifier', 'Classifier', 'Classifier', 'Classifier', 'Classifier', 'Requires-Python', 'Provides-Extra', 'Requires-Dist', 'Requires-Dist']
```

You can also get a `distribution's version number`, list its
`constituent files`, and get a list of the distribution's
`requirements`.

**`PackageNotFoundError`**

   Subclass of `ModuleNotFoundError` raised by several functions in this
   module when queried for a distribution package which is not installed in the
   current Python environment.

**`MetadataNotFound`**

   Subclass of `FileNotFoundError` raised when attempting to load metadata
   from a distribution folder that is empty or otherwise does not contain a
   metadata file.

---
Source: Python documentation, https://docs.python.org/3/library/importlib.metadata.html. Licence: PSF License 2, examples 0BSD.
