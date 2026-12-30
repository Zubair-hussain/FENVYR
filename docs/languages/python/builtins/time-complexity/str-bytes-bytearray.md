# Time complexity of operations on built-in types: str, bytes, bytearray

`str` and `bytes` objects are immutable sequences of characters and
bytes, respectively. As with tuples, copying one returns the original object.
A `bytearray` is mutable, and additionally supports the mutating operations
of `list` (except `sort`), at the same costs. However, deleting at
the front with `del` (`del b[0]`, `del b[:k]`) only advances the start of
the buffer instead of moving the remaining bytes, and is amortized *O*\ (1).

   * - Operation
     - Complexity
   * - Get item (`s[k]`)
     - *O*\ (1)
   * - Get slice (`s[i:j]`)
     - *O*\ (*j* - *i*)
   * - Concatenate (`s + t`) [10]_
     - *O*\ (len(*s*) + len(*t*))
   * - Multiply (`s * k`)
     - *O*\ (*nk*)
   * - Substring search (`x in s`, `s.find(x)`, `s.index(x)`) [11]_
     - *O*\ (*n*)
   * - Reverse substring search (`s.rfind(x)`, `s.rindex(x)`) [11]_ [12]_
     - *O*\ (*n* × len(*x*))
   * - Encode or decode [13]_
     - *O*\ (*n*)
   * - Iteration
     - *O*\ (*n*)
   * - Get length (`len(s)`) [5]_
     - *O*\ (1)

---
Source: Python documentation, https://docs.python.org/3/builtins/time-complexity.html. Licence: PSF License 2, examples 0BSD.
