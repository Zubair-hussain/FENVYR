# Extending/Embedding FAQ: Can I create an object class with some methods implemented in C and others in Python (e.g. through inheritance)?

Yes, you can inherit from built-in classes such as `int`, `list`,
`dict`, etc.

The Boost Python Library (BPL, https://www.boost.org/libs/python/doc/index.html)
provides a way of doing this from C++ (i.e. you can inherit from an extension
class written in C++ using the BPL).

---
Source: Python documentation, https://docs.python.org/3/faq/extending.html. Licence: PSF License 2, examples 0BSD.
