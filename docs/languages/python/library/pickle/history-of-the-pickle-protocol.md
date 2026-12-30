# pickle --- Python object serialization: History of the pickle protocol

The protocol for `pickle` has evolved over the course of multiple iterations:

- Version 0: the original "human-readable" protocol.
- Version 1: updates pickle to a binary format.
- Version 2: improves efficiency, establishes version numbers, and introduces extensions via `copyreg`. See `307`.
- Verison 3: adds support for Python 3 features like `bytes` objects.
- Version 4: makes multiple improvements, especially for pickling large objects. See `3154`.
- Version 5: makes further improvements for large objects and introduces `out-of-band buffer` support. See `574`.

**See also:**

   Module `copyreg`
      Pickle interface constructor registration for extension types.

   Module `pickletools`
      Tools for working with and analyzing pickled data.

   Module `shelve`
      Indexed databases of objects; uses `pickle`.

   Module `copy`
      Shallow and deep object copying.

   Module `marshal`
      High-performance serialization of built-in types.

---
Source: Python documentation, https://docs.python.org/3/library/pickle.html. Licence: PSF License 2, examples 0BSD.
