# Time complexity of operations on built-in types: set, frozenset

See `dict` as the `set` and `frozenset` implementations are
similar, and the same caveats apply.
In the worst case, *O*\ (1) operations instead take *O*\ (*n*) time,
and operations that look up every element degrade accordingly.

A `frozenset` is `immutable`, so it does not support adding,
discarding, or the in-place update operations. The others below apply to it at
the same costs.

   * - Operation
     - Complexity
   * - `x in s`
     - *O*\ (1)
   * - Copy (`s.copy()`) [6]_ [7]_
     - *O*\ (*n*)
   * - Add (`s.add(x)`) [1]_
     - *O*\ (1)
   * - Discard (`s.discard(x)`, `s.remove(x)`)
     - *O*\ (1)
   * - Union (`s1 | s2`, `s1.union(s2)`) [7]_
     - *O*\ (len(*s1*) + len(*s2*))
   * - Update (`s1 |= s2`, `s1.update(s2)`) [1]_ [7]_
     - *O*\ (len(*s2*))
   * - Intersection (`s1 & s2`, `s1.intersection(s2)`) [7]_ [8]_
     - *O*\ (min(len(*s1*), len(*s2*)))
   * - Intersection update (`s1 &= s2`, `s1.intersection_update(s2)`) [1]_ [7]_ [8]_
     - *O*\ (min(len(*s1*), len(*s2*)))
   * - Difference (`s1 - s2`, `s1.difference(s2)`) [7]_ [9]_
     - *O*\ (len(*s1*))
   * - Difference update (`s1 -= s2`, `s1.difference_update(s2)`) [1]_ [7]_ [8]_
     - *O*\ (min(len(*s1*), len(*s2*)))
   * - Symmetric difference (`s1 ^ s2`, `s1.symmetric_difference(s2)`) [7]_
     - *O*\ (len(*s1*) + len(*s2*))
   * - Symmetric difference update (`s1 ^= s2`, `s1.symmetric_difference_update(s2)`) [1]_ [7]_
     - *O*\ (len(*s2*))
   * - Get length (`len(s)`) [5]_
     - *O*\ (1)

---
Source: Python documentation, https://docs.python.org/3/builtins/time-complexity.html. Licence: PSF License 2, examples 0BSD.
