# Migrating to Stable ABI for free threading (abi3t): Why do this

The typical reason to use the Stable ABI is to reduce the number of artifacts
that you need to build and distribute for each version of your library.

Without the Stable ABI, you must build a separate shared library, and typically
a *wheel* distribution, for each feature version of CPython you wish
to support.
For example, each tag in the following table represents a separate
library/wheel:

+-----------------+-----------------------+------------------------+
| CPython version | Non-free-threaded     | Free-threaded          |
+=================+=======================+========================+
| 3.12            | `cpython-312`       | ---                    |
+-----------------+-----------------------+------------------------+
| 3.13            | `cpython-313`       | `cpython-313t`       |
+-----------------+-----------------------+------------------------+
| 3.14            | `cpython-314`       | `cpython-314t`       |
+-----------------+-----------------------+------------------------+
| 3.15            | `cpython-315`       | `cpython-315t`       |
+-----------------+-----------------------+------------------------+
| 3.16            | `cpython-316`       | `cpython-316t`       |
+-----------------+-----------------------+------------------------+
| Later versions  | `cpython-3{XX}` | `cpython-3{XX}t` |
+-----------------+-----------------------+------------------------+

That's a lot of builds, especially when multiplied by the number
of supported platforms.

With the Stable ABI (`abi3`, introduced in CPython 3.2), a single extension
(per platform) can cover all *non-free-threaded* builds of CPython:

+-----------------+-------------------+------------------------+
| CPython version | Non-free-threaded | Free-threaded          |
+=================+===================+========================+
| 3.12            | `abi3`          | ---                    |
+-----------------+                   +------------------------+
| 3.13            |                   | `cpython-313t`       |
+-----------------+                   +------------------------+
| 3.14            |                   | `cpython-314t`       |
+-----------------+                   +------------------------+
| 3.15            |                   | `cpython-315t`       |
+-----------------+                   +------------------------+
| 3.16            |                   | `cpython-316t`       |
+-----------------+                   +------------------------+
| Later versions  |                   | `cpython-3{XX}t` |
+-----------------+-------------------+------------------------+

The Stable ABI for free-threaded builds (`abi3t`), introduced in
CPython 3.15, does the same for free-threaded builds.
And it's compatible with non-free-threaded ones as well:

+-----------------+-------------------+------------------+
| CPython version | Non-free-threaded | Free-threaded    |
+=================+===================+==================+
| 3.12            | `abi3` *        | ---              |
+-----------------+                   +------------------+
| 3.13            |                   | `cpython-313t` |
+-----------------+                   +------------------+
| 3.14            |                   | `cpython-314t` |
+-----------------+-------------------+------------------+
| 3.15            | `abi3t`                            |
+-----------------+                                      +
| 3.16            |                                      |
+-----------------+                                      +
| Later versions  |                                      |
+-----------------+-------------------+------------------+

\* (As above, the `abi3` extension is compatible with all non-free-threaded
builds; even the 3.15+ ones that this table "attributes" to `abi3t`.)

### Why *not* do this

There are two main downsides to the Stable ABI.

First, your extension may become slower, since the Stable ABI prioritizes
compatibility over performance.
The difference is usually not noticeable, and often can be mitigated by
using the same source to build both a Stable ABI build and a few
version-specific ones for "tier 1" CPython versions.

Second, not all of the C API is available.
Extensions need to be ported to build for the Stable ABI, which may be difficult
or, in rare cases, impossible.

Specifically, `abi3t` requires APIs added in CPython 3.15.
If you want to build your extension for older versions of CPython from the
same source, you have two main options:

- Use preprocessor conditionals.

  When following this guide, use `#ifdef Py_TARGET_ABI3T` blocks whenever
  you are told to do a change that breaks the build on CPython versions you
  care about. Keep the pre-existing code in `#else` blocks.

  For hand-written C extensions, this approach is reasonable down to
  CPython 3.12, due to additions introduced in `697`.
  Keeping compatibility with 3.11 and below may be worth it for code
  generators (for example, Cython).

- Do not port to `abi3t`, and continue building separate extensions for
  each version of CPython, until you can drop support for the older versions.

  This is a valid approach. Not all extensions need to switch to `abi3t`
  right now.

---
Source: Python documentation, https://docs.python.org/3/howto/abi3t-migration.html. Licence: PSF License 2, examples 0BSD.
