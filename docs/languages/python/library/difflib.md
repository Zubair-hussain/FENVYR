# difflib --- Helpers for computing deltas

**`difflib`**

**Source code:** `Lib/difflib.py`

   import sys
   from difflib import *

--------------

This module provides classes and functions for comparing sequences.
Most of them compare sequences of text lines (for example lists of strings,
or `file objects`) and
produce `diffs` -- reports on the differences.
Diffs can be produced in various formats, including HTML and context
and unified diffs -- formats produced by tools like
`diff` and `git diff`.

Comparisons are done using a matching algorithm implemented in
`SequenceMatcher` -- a flexible class for comparing pairs of sequences
of any type, not just text, so long as the sequence elements are
`hashable`.

---
Source: Python documentation, https://docs.python.org/3/library/difflib.html. Licence: PSF License 2, examples 0BSD.
