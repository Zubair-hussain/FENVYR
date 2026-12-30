# C API extension support for free threading: Borrowed References

Some C API functions return `borrowed references`.
These APIs are not thread-safe if the containing object is modified
concurrently.  For example, it's not safe to use `PyList_GetItem`
if the list may be modified concurrently.

The following table lists some borrowed reference APIs and their replacements
that return `strong references`.

+-----------------------------------+-----------------------------------+
| Borrowed reference API            | Strong reference API              |
+===================================+===================================+
| `PyList_GetItem`          | `PyList_GetItemRef`       |
+-----------------------------------+-----------------------------------+
| `PyList_GET_ITEM`         | `PyList_GetItemRef`       |
+-----------------------------------+-----------------------------------+
| `PyDict_GetItem`          | `PyDict_GetItemRef`       |
+-----------------------------------+-----------------------------------+
| `PyDict_GetItemWithError` | `PyDict_GetItemRef`       |
+-----------------------------------+-----------------------------------+
| `PyDict_GetItemString`    | `PyDict_GetItemStringRef` |
+-----------------------------------+-----------------------------------+
| `PyDict_SetDefault`       | `PyDict_SetDefaultRef`    |
+-----------------------------------+-----------------------------------+
| `PyDict_Next`             | none (see `PyDict_Next`)     |
+-----------------------------------+-----------------------------------+
| `PyWeakref_GetObject`    | `PyWeakref_GetRef`        |
+-----------------------------------+-----------------------------------+
| `PyWeakref_GET_OBJECT`   | `PyWeakref_GetRef`        |
+-----------------------------------+-----------------------------------+
| `PyImport_AddModule`      | `PyImport_AddModuleRef`   |
+-----------------------------------+-----------------------------------+
| `PyCell_GET`              | `PyCell_Get`              |
+-----------------------------------+-----------------------------------+

Not all APIs that return borrowed references are problematic.  For
example, `PyTuple_GetItem` is safe because tuples are immutable.
Similarly, not all uses of the above APIs are problematic.  For example,
`PyDict_GetItem` is often used for parsing keyword argument
dictionaries in function calls; those keyword argument dictionaries are
effectively private (not accessible by other threads), so using borrowed
references in that context is safe.

Some of these functions were added in Python 3.13.  You can use the
[pythoncapi-compat](https://github.com/python/pythoncapi-compat) package
to provide implementations of these functions for older Python versions.

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-extensions.html. Licence: PSF License 2, examples 0BSD.
