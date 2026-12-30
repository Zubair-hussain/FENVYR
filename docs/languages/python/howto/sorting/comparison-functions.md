# Sorting techniques: Comparison Functions

Unlike key functions that return an absolute value for sorting, a comparison
function computes the relative ordering for two inputs.

For example, a [balance scale](https://upload.wikimedia.org/wikipedia/commons/1/17/Balance_à_tabac_1850.JPG)
compares two samples giving a relative ordering: lighter, equal, or heavier.
Likewise, a comparison function such as `cmp(a, b)` will return a negative
value for less-than, zero if the inputs are equal, or a positive value for
greater-than.

It is common to encounter comparison functions when translating algorithms from
other languages.  Also, some libraries provide comparison functions as part of
their API.  For example, `locale.strcoll` is a comparison function.

To accommodate those situations, Python provides
`functools.cmp_to_key` to wrap the comparison function
to make it usable as a key function:

```python
sorted(words, key=cmp_to_key(strcoll))  # locale-aware sort order
```

---
Source: Python documentation, https://docs.python.org/3/howto/sorting.html. Licence: PSF License 2, examples 0BSD.
