# Extending/Embedding FAQ: How can I evaluate an arbitrary Python expression from C?

Call the function `PyRun_String` from the previous question with the
start symbol `Py_eval_input`; it parses an expression, evaluates it and
returns its value.

---
Source: Python documentation, https://docs.python.org/3/faq/extending.html. Licence: PSF License 2, examples 0BSD.
