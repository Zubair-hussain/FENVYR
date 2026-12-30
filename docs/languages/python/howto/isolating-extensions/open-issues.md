# Isolating extension modules: Open Issues

Several issues around per-module state and heap types are still open.

Discussions about improving the situation are best held on the [discuss forum under c-api tag](https://discuss.python.org/c/core-dev/c-api/30).

### Per-Class Scope

It is currently (as of Python 3.11) not possible to attach state to individual
*types* without relying on CPython implementation details (which may change
in the future—perhaps, ironically, to allow a proper solution for
per-class scope).

### Lossless Conversion to Heap Types

The heap type API was not designed for "lossless" conversion from static types;
that is, creating a type that works exactly like a given static type.

---
Source: Python documentation, https://docs.python.org/3/howto/isolating-extensions.html. Licence: PSF License 2, examples 0BSD.
