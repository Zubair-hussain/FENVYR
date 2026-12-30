# Migrating to Stable ABI for free threading (abi3t): Prerequisites

This guide assumes that you have an extension written directly in C (or C++),
which you want to port to `abi3t`.

If your extension uses a code generator (like Cython) or language binding
(like PyO3), it's best to wait until that tool has support for `abi3t`.
If you maintain such a tool, you might be able to adapt the instructions
here for your tool.

### Non-free-threaded Stable ABI

Your extension should support the non-free-threaded Stable ABI (`abi3`).
If not, either port it first, or follow this guide but be prepared to fix
issues it does not mention.

### Free-threading support

While it's technically not a hard prerequisite, you will most likely want to
prepare your extension for free threading before you port it to `abi3t`.
See `freethreading-extensions-howto` for instructions.

**See also:**

   [Porting Extension Modules to Support Free-Threading](https://py-free-threading.github.io/porting/):
   A community-maintained porting guide for extension authors.

### Isolating extension modules

Your module should use `multi-phase initialization`,
and it should either be isolated or limit itself to be loaded at most once
per process.
If it is not your case, follow `isolating-extensions-howto` first.
(See the `opt-out section` for a shortcut.)

### Avoiding variable-sized types

If your extension defines variable-sized types (using `Py_tp_itemsize`
or `PyTypeObject.tp_itemsize`), it cannot be ported to
`abi3t` 3.15.

---
Source: Python documentation, https://docs.python.org/3/howto/abi3t-migration.html. Licence: PSF License 2, examples 0BSD.
