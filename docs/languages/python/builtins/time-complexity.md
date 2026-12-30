# Time complexity of operations on built-in types

This page documents the time complexity of various operations on built-in types
in CPython. Other Python implementations may have different performance
characteristics. Additionally, the listed costs assume exact built-in types, as
instances of subclasses may have different costs.

We use |big O notation|_ to describe how the running time of an operation grows
with the size of its inputs. Unless stated otherwise, *n* denotes the number of
elements currently in the container, and *k* is the value of a numeric
parameter, such as an index or a repeat count.

---
Source: Python documentation, https://docs.python.org/3/builtins/time-complexity.html. Licence: PSF License 2, examples 0BSD.
