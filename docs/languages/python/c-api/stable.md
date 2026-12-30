# C API and ABI Stability

Unless documented otherwise, Python's C API is covered by the Backwards
Compatibility Policy, `387`.
Most changes to it are source-compatible (typically by only adding new API).
Changing existing API or removing API is only done after a deprecation period
or to fix serious issues.

CPython's Application Binary Interface (ABI) is forward- and
backwards-compatible across a minor release (if these are compiled the same
way; see `stable-abi-platform` below).
So, code compiled for Python 3.10.0 will work on 3.10.8 and vice versa,
but will need to be compiled separately for 3.9.x and 3.11.x.

There are two tiers of C API with different stability expectations:

- `Unstable API`, may change in minor versions without
  a deprecation period. It is marked by the `PyUnstable` prefix in names.
- `Limited API`, is compatible across several minor releases.
  When `Py_LIMITED_API` is defined, only this subset is exposed
  from `Python.h`.

These are discussed in more detail below.

Names prefixed by an underscore, such as `_Py_InternalState`,
are private API that can change without notice even in patch releases.
If you need to use this API, consider reaching out to
[CPython developers](https://discuss.python.org/c/core-dev/c-api/30)
to discuss adding public API for your use case.

---
Source: Python documentation, https://docs.python.org/3/c-api/stable.html. Licence: PSF License 2, examples 0BSD.
