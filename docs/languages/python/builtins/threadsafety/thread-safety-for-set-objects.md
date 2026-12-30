# Thread Safety Guarantees: Thread safety for set objects

The `len` function is lock-free and `atomic`.

The following read operation is lock-free. It does not block concurrent
modifications and may observe intermediate states from operations that
hold the per-object lock:

```python
elem in s    # set.__contains__
```

This operation may compare elements using `object.__eq__`, which can
execute arbitrary Python code. During such comparisons, the set may be
modified by another thread. For built-in types like `str`,
`int`, and `float`, `__eq__` does not release the
underlying lock during comparisons and this is not a concern.

All other operations from here on hold the per-object lock.

Adding or removing a single element is safe to call from multiple threads
and will not corrupt the set:

```python
s.add(elem)      # add element
s.remove(elem)   # remove element, raise if missing
s.discard(elem)  # remove element if present
s.pop()          # remove and return arbitrary element
```

These operations also compare elements, so the same `object.__eq__`
considerations as above apply.

The `set.copy` method returns a new object and holds the per-object lock
for the duration so that it is always atomic.

The `set.clear` method holds the lock for its duration. Other
threads cannot observe elements being removed.

The following operations only accept `set` or `frozenset`
as operands and always lock both objects:

```python
s |= other                   # other must be set/frozenset
s &= other                   # other must be set/frozenset
s -= other                   # other must be set/frozenset
s ^= other                   # other must be set/frozenset
s & other                    # other must be set/frozenset
s | other                    # other must be set/frozenset
s - other                    # other must be set/frozenset
s ^ other                    # other must be set/frozenset
```

`set.update`, `set.union`, `set.intersection` and
`set.difference` can take multiple iterables as arguments. They all
iterate through all the passed iterables and do the following:

   * `set.update` and `set.union` lock both objects only when
     the other operand is a `set`, `frozenset`, or `dict`.
   * `set.intersection` and `set.difference` always try to lock
     all objects.

`set.symmetric_difference` tries to lock both objects.

The update variants of the above methods also have some differences between
them:

   * `set.difference_update` and `set.intersection_update` try
     to lock all objects one-by-one.
   * `set.symmetric_difference_update` only locks the arguments if it is
     of type `set`, `frozenset`, or `dict`.

The following methods always try to lock both objects:

```python
s.isdisjoint(other)          # both locked
s.issubset(other)            # both locked
s.issuperset(other)          # both locked
```

Operations that involve multiple accesses, as well as iteration, are never
atomic:

```python
# NOT atomic: check-then-act
if elem in s:
      s.remove(elem)

# NOT thread-safe: iteration while modifying
for elem in s:
      process(elem)  # another thread may modify s
```

Consider external synchronization when sharing `set` instances
across threads.  See `freethreading-python-howto` for more information.

---
Source: Python documentation, https://docs.python.org/3/builtins/threadsafety.html. Licence: PSF License 2, examples 0BSD.
