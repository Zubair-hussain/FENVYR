# Migrating to Stable ABI for free threading (abi3t): Testing

Note that when you build an extension compatible with multiple versions of
CPython, you should always *test* it with each version it supports (for
example, 3.15, 3.16, and so on).
The Stable ABI only guarantees *ABI* compatibility; there may also be behavior
changes -- both intentional ones (covered by `387`) and bugs.

Be sure to run tests on both free-threaded and non-free-threaded builds
of CPython.

If they pass, congratulations! You have an `abi3t` extension.

---
Source: Python documentation, https://docs.python.org/3/howto/abi3t-migration.html. Licence: PSF License 2, examples 0BSD.
