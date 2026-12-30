# C API and ABI Stability: Unstable C API

Any API named with the `PyUnstable` prefix exposes CPython implementation
details, and may change in every minor release (e.g. from 3.9 to 3.10) without
any deprecation warnings.
However, it will not change in a bugfix release (e.g. from 3.10.0 to 3.10.1).

It is generally intended for specialized, low-level tools like debuggers.

Projects that use this API are expected to follow
CPython development and spend extra effort adjusting to changes.

---
Source: Python documentation, https://docs.python.org/3/c-api/stable.html. Licence: PSF License 2, examples 0BSD.
