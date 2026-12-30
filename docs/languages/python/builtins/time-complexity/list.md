# Time complexity of operations on built-in types: list

Lists are mutable sequences; for more detail on the implementation see
`how-are-lists-implemented`. The largest costs come from growing beyond the
current allocation size (because everything must move), or from inserting or
deleting somewhere near the beginning (because everything after that must move).
If you need to add or remove at both ends, consider using a
`collections.deque` instead.

   * - Operation
     - Complexity
   * - Copy (`l.copy()`)
     - *O*\ (*n*)
   * - Append (`l.append(x)`) [1]_
     - *O*\ (1)
   * - Pop (`l.pop(k)`) [1]_ [2]_
     - *O*\ (*n* - *k*)
   * - Insert (`l.insert(k, x)`) [1]_ [2]_
     - *O*\ (*n* - *k*)
   * - Get item (`l[k]`)
     - *O*\ (1)
   * - Set item (`l[k] = x`)
     - *O*\ (1)
   * - Delete item (`del l[k]`) [2]_
     - *O*\ (*n* - *k*)
   * - Iteration
     - *O*\ (*n*)
   * - Get slice (`l[i:j]`)
     - *O*\ (*j* - *i*)
   * - Set slice (`l[i:j] = t`) [1]_
     - *O*\ (*j* - *i*) if len(*t*) == *j* - *i*,
       otherwise *O*\ (*n* - *i* + len(*t*))
   * - Delete slice (`del l[i:j]`)
     - *O*\ (*n* - *i*)
   * - Extend (`l.extend(t)`) [1]_ [3]_
     - *O*\ (len(*t*))
   * - Sort (`l.sort()`) [4]_
     - *O*\ (*n* log *n*)
   * - Concatenate (`l1 + l2`)
     - *O*\ (len(*l1*) + len(*l2*))
   * - Multiply (`l * k`)
     - *O*\ (*nk*)
   * - `x in l`
     - *O*\ (*n*)
   * - `min(l)`, `max(l)`
     - *O*\ (*n*)
   * - Get length (`len(l)`) [5]_
     - *O*\ (1)

---
Source: Python documentation, https://docs.python.org/3/builtins/time-complexity.html. Licence: PSF License 2, examples 0BSD.
