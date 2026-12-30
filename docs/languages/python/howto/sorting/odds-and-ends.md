# Sorting techniques: Odds and Ends

* For locale aware sorting, use `locale.strxfrm` for a key function or
  `locale.strcoll` for a comparison function.  This is necessary
  because "alphabetical" sort orderings can vary across cultures even
  if the underlying alphabet is the same.

* The *reverse* parameter still maintains sort stability (so that records with
  equal keys retain the original order). Interestingly, that effect can be
  simulated without the parameter by using the builtin `reversed` function
  twice:

```python
>>> data = [('red', 1), ('blue', 1), ('red', 2), ('blue', 2)]
>>> standard_way = sorted(data, key=itemgetter(0), reverse=True)
>>> double_reversed = list(reversed(sorted(reversed(data), key=itemgetter(0))))
>>> assert standard_way == double_reversed
>>> standard_way
[('red', 1), ('red', 2), ('blue', 1), ('blue', 2)]
```

* The sort routines use `<` when making comparisons
  between two objects. So, it is easy to add a standard sort order to a class by
  defining an `object.__lt__` method:

```python
>>> Student.__lt__ = lambda self, other: self.age < other.age
>>> sorted(student_objects)
[('dave', 'B', 10), ('jane', 'B', 12), ('john', 'A', 15)]
```

  However, note that `<` can fall back to using `object.__gt__` if
  `object.__lt__` is not implemented (see `object.__lt__`
  for details on the mechanics).  To avoid surprises, `8`
  recommends that all six comparison methods be implemented.
  The `functools.total_ordering` decorator is provided to make that
  task easier.

* Key functions need not depend directly on the objects being sorted. A key
  function can also access external resources. For instance, if the student grades
  are stored in a dictionary, they can be used to sort a separate list of student
  names:

```python
>>> students = ['dave', 'john', 'jane']
>>> newgrades = {'john': 'F', 'jane':'A', 'dave': 'C'}
>>> sorted(students, key=newgrades.__getitem__)
['jane', 'dave', 'john']
```

---
Source: Python documentation, https://docs.python.org/3/howto/sorting.html. Licence: PSF License 2, examples 0BSD.
