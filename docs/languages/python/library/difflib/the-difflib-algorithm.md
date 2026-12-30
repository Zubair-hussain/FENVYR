# difflib --- Helpers for computing deltas: The difflib algorithm

The algorithm used in `SequenceMatcher` predates, and is a little
fancier than, an algorithm published in the late 1980s by Ratcliff and
Obershelp under the hyperbolic name "gestalt pattern matching."
The idea is to find the longest contiguous subsequence common to both inputs,
then recursively handle the pieces of the sequences to the left and to the
right of the matching subsequence.

**See also:**

   [Pattern Matching: The Gestalt Approach](https://jacobfilipp.com/DrDobbs/articles/DDJ/1988/8807/8807c/8807c.htm)
      Discussion of a similar algorithm by John W. Ratcliff and D. E. Metzener. This
      was published in Dr. Dobb's Journal in July, 1988.

As an extension to the Ratcliff and Obershelp algorithm, `difflib`
searches for the longest *junk-free* contiguous subsequence.
See the `difflib-junk` section for details.

**CPython detail:** Timing

   The basic Ratcliff-Obershelp algorithm is cubic time in the worst
   case and quadratic time in the expected case.
   `difflib`'s algorithm is quadratic time for the worst case and has
   expected-case behavior dependent in a complicated way on how many elements
   the sequences have in common;
   best case time is linear.

---
Source: Python documentation, https://docs.python.org/3/library/difflib.html. Licence: PSF License 2, examples 0BSD.
