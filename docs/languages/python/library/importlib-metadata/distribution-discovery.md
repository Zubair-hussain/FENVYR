# importlib.metadata -- Accessing package metadata: Distribution Discovery

By default, this package provides built-in support for discovery of metadata
for file system and zip file [Distribution Package](https://packaging.python.org/en/latest/glossary/#term-Distribution-Package)\s.
This metadata finder search defaults to `sys.path`, but varies slightly in how it interprets those values from how other import machinery does. In particular:

- `importlib.metadata` does not honor `bytes` objects on `sys.path`.
- `importlib.metadata` will incidentally honor `pathlib.Path` objects on `sys.path` even though such values will be ignored for imports.

**`DistributionFinder`**

   A `importlib.abc.MetaPathFinder` subclass capable of discovering
   installed distributions.

   Custom providers should implement this interface in order to
   supply metadata.

    **`Context(**kwargs)`**

       A `Context` gives a custom provider a means to
       solicit additional details from the callers of distribution discovery
       functions like `distributions` or `Distribution.discover`
       beyond `.name` and `.path` when searching
       for distributions.

       For example, a provider could expose suites of packages in either a
       "public" or "private" `realm`. A caller of distribution discovery
       functions may wish to query only for distributions in a particular realm
       and could call `distributions(realm="private")` to signal to the
       custom provider to only include distributions from that
       realm.

       Each `DistributionFinder` must expect any parameters and should
       attempt to honor the canonical parameters defined below when
       appropriate.

       See the section on `implementing-custom-providers` for more details.

       **`name`**

          Specific name for which a distribution finder should match.

          A `.name` of `None` matches all distributions.

       **`path`**

          A property providing the sequence of directory paths that a
          distribution finder should search.

          Typically refers to Python installed package paths such as
          "site-packages" directories and defaults to `sys.path`.

**`distributions(**kwargs)`**

   Returns an iterable of `Distribution` instances for all packages.

   The *kwargs* argument may contain either a keyword argument `context`, a
   `DistributionFinder.Context` instance, or pass keyword arguments for
   constructing a new `DistributionFinder.Context`. The
   `DistributionFinder.Context` is used to modify the search for
   distributions.

---
Source: Python documentation, https://docs.python.org/3/library/importlib.metadata.html. Licence: PSF License 2, examples 0BSD.
