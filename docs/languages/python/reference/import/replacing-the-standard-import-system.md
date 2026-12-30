# The import system: Replacing the standard import system

The most reliable mechanism for replacing the entire import system is to
delete the default contents of `sys.meta_path`, replacing them
entirely with a custom meta path hook.

If it is acceptable to only alter the behaviour of import statements
without affecting other APIs that access the import system, then replacing
the builtin `__import__` function may be sufficient.

To selectively prevent the import of some modules from a hook early on the
meta path (rather than disabling the standard import system entirely),
it is sufficient to raise `ModuleNotFoundError` directly from
`importlib.abc.MetaPathFinder.find_spec` instead of returning
`None`. The latter indicates that the meta path search should continue,
while raising an exception terminates it immediately.

---
Source: Python documentation, https://docs.python.org/3/reference/import.html. Licence: PSF License 2, examples 0BSD.
