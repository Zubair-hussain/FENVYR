# Time complexity of operations on built-in types: range

A `range` object computes its items on demand from its *start*, *stop* and
*step* values, so most operations do not depend on the length of the range.

   * - Operation
     - Complexity
   * - Get item (`r[k]`)
     - *O*\ (1)
   * - Get slice (`r[i:j]`)
     - *O*\ (1)
   * - `x in r` [15]_
     - *O*\ (1)
   * - Index and count (`r.index(x)`, `r.count(x)`) [15]_
     - *O*\ (1)
   * - Iteration
     - *O*\ (*n*)
   * - `min(r)`, `max(r)`
     - *O*\ (*n*)
   * - Get length (`len(r)`) [5]_
     - *O*\ (1)

---
Source: Python documentation, https://docs.python.org/3/builtins/time-complexity.html. Licence: PSF License 2, examples 0BSD.
