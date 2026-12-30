# Time complexity of operations on built-in types: dict, frozendict

The times listed for dict objects are average-case times, as they assume the
hash function for the objects is sufficiently robust to make collisions
uncommon. They also assume the keys are well-distributed among the set of
possible keys. In the worst case, when every key hashes to the same value,
each of the *O*\ (1) operations below instead takes *O*\ (*n*) time. They also
assume that hashing and comparing a key is *O*\ (1). For more detail on the
implementation, see `how-are-dictionaries-implemented`.

A `frozendict` is immutable, so it does not support setting, deleting,
or updating items. The other operations below apply to it at the same costs.

   * - Operation
     - Complexity
   * - `key in d`
     - *O*\ (1)
   * - Copy (`d.copy()`) [6]_ [7]_
     - *O*\ (*n*)
   * - Get item (`d[key]`, `d.get(key)`)
     - *O*\ (1)
   * - Set item (`d[key] = value`) [1]_
     - *O*\ (1)
   * - Delete item (`del d[key]`, `d.pop(key)`)
     - *O*\ (1)
   * - Update (`d.update(t)`, `d |= t`) [1]_ [3]_ [7]_
     - *O*\ (len(*t*))
   * - Iteration [7]_
     - *O*\ (*n*)
   * - Get length (`len(d)`) [5]_
     - *O*\ (1)

---
Source: Python documentation, https://docs.python.org/3/builtins/time-complexity.html. Licence: PSF License 2, examples 0BSD.
