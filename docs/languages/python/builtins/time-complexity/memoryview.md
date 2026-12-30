# Time complexity of operations on built-in types: memoryview

`memoryview` objects allow Python code to access the internal data
of an object that supports the `buffer protocol` without
copying. In particular, slicing a memory view returns a new view onto the same
buffer.

   * - Operation
     - Complexity
   * - Create (`memoryview(obj)`)
     - *O*\ (1)
   * - Get item (`v[k]`)
     - *O*\ (1)
   * - Get slice (`v[i:j]`)
     - *O*\ (1)
   * - Index (`v.index(x)`) [11]_ [14]_
     - *O*\ (*n*)
   * - Count (`v.count(x)`) [14]_
     - *O*\ (*n*)
   * - Convert to bytes (`v.tobytes()`, `bytes(v)`)
     - *O*\ (*n*)
   * - Get length (`len(v)`) [5]_
     - *O*\ (1)

---
Source: Python documentation, https://docs.python.org/3/builtins/time-complexity.html. Licence: PSF License 2, examples 0BSD.
