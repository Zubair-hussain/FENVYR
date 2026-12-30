# Time complexity of operations on built-in types: tuple

A `tuple` is an `immutable` sequence. Because a tuple can never
change, there are no insertion or deletion costs, and making a copy simply
returns the same object, so is constant time (*O*\ (1)).

   * - Operation
     - Complexity
   * - Copy (`tuple(t)`)
     - *O*\ (1)
   * - Get item (`t[k]`)
     - *O*\ (1)
   * - Get slice (`t[i:j]`)
     - *O*\ (*j* - *i*)
   * - Concatenate (`t1 + t2`)
     - *O*\ (len(*t1*) + len(*t2*))
   * - Multiply (`t * k`)
     - *O*\ (*nk*)
   * - Iteration
     - *O*\ (*n*)
   * - `x in t`
     - *O*\ (*n*)
   * - `min(t)`, `max(t)`
     - *O*\ (*n*)
   * - Get length (`len(t)`) [5]_
     - *O*\ (1)

---
Source: Python documentation, https://docs.python.org/3/builtins/time-complexity.html. Licence: PSF License 2, examples 0BSD.
