# Extending/Embedding FAQ: How can I execute arbitrary Python statements from C?

The highest-level function to do this is `PyRun_SimpleString` which takes
a single string argument to be executed in the context of the module
`__main__` and returns `0` for success and `-1` when an exception occurred
(including `SyntaxError`).  If you want more control, use
`PyRun_String`; see the source for `PyRun_SimpleString` in
`Python/pythonrun.c`.

---
Source: Python documentation, https://docs.python.org/3/faq/extending.html. Licence: PSF License 2, examples 0BSD.
