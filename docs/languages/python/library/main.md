# __main__ --- Top-level code environment

**`__main__`**

              interfaces, import-time behavior, and `__name__ == '__main__'`.

--------------

In Python, the special name `__main__` is used for two important constructs:

1. the name of the top-level environment of the program, which can be
   checked using the `__name__ == '__main__'` expression; and
2. the `__main__.py` file in Python packages.

Both of these mechanisms are related to Python modules; how users interact with
them and how they interact with each other.  They are explained in detail
below.  If you're new to Python modules, see the tutorial section
`tut-modules` for an introduction.

---
Source: Python documentation, https://docs.python.org/3/library/__main__.html. Licence: PSF License 2, examples 0BSD.
