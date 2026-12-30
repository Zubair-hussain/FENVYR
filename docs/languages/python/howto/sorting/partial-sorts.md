# Sorting techniques: Partial Sorts

Some applications require only some of the data to be ordered.  The standard
library provides several tools that do less work than a full sort:

* `min` and `max` return the smallest and largest values,
  respectively.  These functions make a single pass over the input data and
  require almost no auxiliary memory.

* `heapq.nsmallest` and `heapq.nlargest` return
  the *n* smallest and largest values, respectively.  These functions
  make a single pass over the data keeping only *n* elements in memory
  at a time.  For values of *n* that are small relative to the number of
  inputs, these functions make far fewer comparisons than a full sort.

* `heapq.heappush` and `heapq.heappop` create and maintain a
  partially sorted arrangement of data that keeps the smallest element
  at position `0`.  These functions are suitable for implementing
  priority queues which are commonly used for task scheduling.

---
Source: Python documentation, https://docs.python.org/3/howto/sorting.html. Licence: PSF License 2, examples 0BSD.
