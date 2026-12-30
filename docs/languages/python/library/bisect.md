# bisect --- Array bisection algorithm

**`bisect`**

**Source code:** `Lib/bisect.py`

--------------

This module provides support for maintaining a list in sorted order without
having to sort the list after each insertion.  For long lists of items with
expensive comparison operations, this can be an improvement over
linear searches or frequent resorting.

The module is called `bisect` because it uses a basic bisection
algorithm to do its work.  Unlike other bisection tools that search for a
specific value, the functions in this module are designed to locate an
insertion point. Accordingly, the functions never call an `object.__eq__`
method to determine whether a value has been found.  Instead, the
functions only call the `object.__lt__` method and will return an insertion
point between values in an array.

**Note:**

   The functions in this module are not thread-safe. If multiple threads
   concurrently use `bisect` functions on the same sequence, this
   may result in undefined behaviour. Likewise, if the provided sequence
   is mutated by a different thread while a `bisect` function
   is operating on it, the result is undefined. For example, using
   `bisect.insort_left` on the same list from multiple threads
   may result in the list becoming unsorted.

The following functions are provided:

**`bisect_left(a, x, lo=0, hi=len(a), *, key=None)`**

   Locate the insertion point for *x* in *a* to maintain sorted order.
   The parameters *lo* and *hi* may be used to specify a subset of the list
   which should be considered; by default the entire list is used.  If *x* is
   already present in *a*, the insertion point will be before (to the left of)
   any existing entries.  The return value is suitable for use as the first
   parameter to `list.insert()` assuming that *a* is already sorted.

   The returned insertion point *ip* partitions the array *a* into two
   slices such that `all(elem < x for elem in a[lo : ip])` is true for the
   left slice and `all(elem >= x for elem in a[ip : hi])` is true for the
   right slice.

   *key* specifies a `key function` of one argument that is used to
   extract a comparison key from each element in the array.  To support
   searching complex records, the key function is not applied to the *x* value.

   If *key* is `None`, the elements are compared directly and
   no key function is called.

   Changed in version 3.10
      Added the *key* parameter.

**`bisect_right(a, x, lo=0, hi=len(a), *, key=None)`**

              bisect(a, x, lo=0, hi=len(a), *, key=None)

   Similar to `bisect.bisect_left`, but returns an insertion point which comes
   after (to the right of) any existing entries of *x* in *a*.

   The returned insertion point *ip* partitions the array *a* into two slices
   such that `all(elem <= x for elem in a[lo : ip])` is true for the left slice and
   `all(elem > x for elem in a[ip : hi])` is true for the right slice.

   Changed in version 3.10
      Added the *key* parameter.

**`insort_left(a, x, lo=0, hi=len(a), *, key=None)`**

   Insert *x* in *a* in sorted order.

   This function first runs `bisect.bisect_left` to locate an insertion point.
   Next, it runs the `sequence.insert` method on *a* to insert *x* at the
   appropriate position to maintain sort order.

   To support inserting records in a table, the *key* function (if any) is
   applied to *x* for the search step but not for the insertion step.

   Keep in mind that the *O*\ (log *n*) search is dominated by the slow *O*\ (*n*)
   insertion step.

   Changed in version 3.10
      Added the *key* parameter.

**`insort_right(a, x, lo=0, hi=len(a), *, key=None)`**

              insort(a, x, lo=0, hi=len(a), *, key=None)

   Similar to `bisect.insort_left`, but inserting *x* in *a* after any existing
   entries of *x*.

   This function first runs `bisect.bisect_right` to locate an insertion point.
   Next, it runs the `sequence.insert` method on *a* to insert *x* at the
   appropriate position to maintain sort order.

   To support inserting records in a table, the *key* function (if any) is
   applied to *x* for the search step but not for the insertion step.

   Keep in mind that the *O*\ (log *n*) search is dominated by the slow *O*\ (*n*)
   insertion step.

   Changed in version 3.10
      Added the *key* parameter.

---
Source: Python documentation, https://docs.python.org/3/library/bisect.html. Licence: PSF License 2, examples 0BSD.
