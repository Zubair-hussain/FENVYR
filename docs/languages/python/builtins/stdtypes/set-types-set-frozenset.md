# Built-in Types: Set Types --- set, frozenset

A `set` object is an unordered collection of distinct `hashable` objects.
Common uses include membership testing, removing duplicates from a sequence, and
computing mathematical operations such as intersection, union, difference, and
symmetric difference.
(For other containers see the built-in `dict`, `list`,
and `tuple` classes, and the `collections` module.)
See `time-complexity` for the costs of the various set operations.

Like other collections, sets support `x in set`, `len(set)`, and ``for x in
set``.  Being an unordered collection, sets do not record element position or
order of insertion.  Accordingly, sets do not support indexing, slicing, or
other sequence-like behavior.

There are currently two built-in set types, `set` and `frozenset`.
The `set` type is mutable --- the contents can be changed using methods
like `set.add` and `set.remove`.
Since it is mutable, it has no hash value and cannot be used as
either a dictionary key or as an element of another set.
The `frozenset` type is immutable and `hashable` ---
its contents cannot be altered after it is created;
it can therefore be used as a dictionary key or as an element of another set.

Non-empty sets (not frozensets) can be created by placing a comma-separated list
of elements within braces, for example: `{'jack', 'sjoerd'}`, in addition to the
`set` constructor.

The constructors for both classes work the same:

**`set(iterable=(), /)`**

           frozenset(iterable=(), /)

   Return a new set or frozenset object whose elements are taken from
   *iterable*.  The elements of a set must be `hashable`.  To
   represent sets of sets, the inner sets must be `frozenset`
   objects.  If *iterable* is not specified, a new empty set is
   returned.

Sets can be created by several means:

* Use a comma-separated list of elements within braces: `{'jack', 'sjoerd'}`
* Use a set comprehension: `{c for c in 'abracadabra' if c not in 'abc'}`
* Use the type constructor: `set()`, `set('foobar')`, `set(['a', 'b', 'foo'])`

Instances of `set` and `frozenset` provide the following
operations:

**`len(s)`**

   Return the number of elements in set *s* (cardinality of *s*).

**`x in s`**

   Test *x* for membership in *s*.

**`x not in s`**

   Test *x* for non-membership in *s*.

**`frozenset.isdisjoint(other, /)`**

            set.isdisjoint(other, /)

   Return `True` if the set has no elements in common with *other*.  Sets are
   disjoint if and only if their intersection is the empty set.

**`frozenset.issubset(other, /)`**

            set.issubset(other, /)

**`set <= other`**

   Test whether every element in the set is in *other*.

**`set < other`**

   Test whether the set is a proper subset of *other*, that is,
   `set <= other and set != other`.

**`frozenset.issuperset(other, /)`**

            set.issuperset(other, /)

**`set >= other`**

   Test whether every element in *other* is in the set.

**`set > other`**

   Test whether the set is a proper superset of *other*, that is, ``set >=
   other and set != other``.

**`frozenset.union(*others)`**

            set.union(*others)

**`set | other | ...`**

   Return a new set with elements from the set and all others.

**`frozenset.intersection(*others)`**

            set.intersection(*others)

**`set & other & ...`**

   Return a new set with elements common to the set and all others.

**`frozenset.difference(*others)`**

            set.difference(*others)

**`set - other - ...`**

   Return a new set with elements in the set that are not in the others.

**`frozenset.symmetric_difference(other, /)`**

            set.symmetric_difference(other, /)

**`set ^ other`**

   Return a new set with elements in either the set or *other* but not both.

**`frozenset.copy()`**

            set.copy()

   Return a shallow copy of the set.

Note, the non-operator versions of `frozenset.union`,
`frozenset.intersection`, `frozenset.difference`, `frozenset.symmetric_difference`, `frozenset.issubset`, and
`frozenset.issuperset` methods will accept any iterable as an argument.  In
contrast, their operator based counterparts require their arguments to be
sets.  This precludes error-prone constructions like `set('abc') & 'cbs'`
in favor of the more readable `set('abc').intersection('cbs')`.

Both `set` and `frozenset` support set to set comparisons. Two
sets are equal if and only if every element of each set is contained in the
other (each is a subset of the other). A set is less than another set if and
only if the first set is a proper subset of the second set (is a subset, but
is not equal). A set is greater than another set if and only if the first set
is a proper superset of the second set (is a superset, but is not equal).

Instances of `set` are compared to instances of `frozenset`
based on their members.  For example, `set('abc') == frozenset('abc')`
returns `True` and so does `set('abc') in set([frozenset('abc')])`.

The subset and equality comparisons do not generalize to a total ordering
function.  For example, any two nonempty disjoint sets are not equal and are not
subsets of each other, so *all* of the following return `False`: `a<b`,
`a==b`, or `a>b`.

Since sets only define partial ordering (subset relationships), the output of
the `list.sort` method is undefined for lists of sets.

Set elements, like dictionary keys, must be `hashable`.

Binary operations that mix `set` instances with `frozenset`
return the type of the first operand.  For example: ``frozenset('ab') |
set('bc')`` returns an instance of `frozenset`.

The following table lists operations available for `set` that do not
apply to immutable instances of `frozenset`:

**`set.update(*others)`**

**`set |= other | ...`**

   Update the set, adding elements from all others.

**`set.intersection_update(*others)`**

**`set &= other & ...`**

   Update the set, keeping only elements found in it and all others.

**`set.difference_update(*others)`**

**`set -= other | ...`**

   Update the set, removing elements found in others.

**`set.symmetric_difference_update(other, /)`**

**`set ^= other`**

   Update the set, keeping only elements found in either set, but not in both.

**`set.add(elem, /)`**

   Add element *elem* to the set.

**`set.remove(elem, /)`**

   Remove element *elem* from the set.  Raises `KeyError` if *elem* is
   not contained in the set.

**`set.discard(elem, /)`**

   Remove element *elem* from the set if it is present.

**`set.pop()`**

   Remove and return an arbitrary element from the set.  Raises
   `KeyError` if the set is empty.

**`set.clear()`**

   Remove all elements from the set.

Note, the non-operator versions of the `set.update`,
`set.intersection_update`, `set.difference_update`, and
`set.symmetric_difference_update` methods will accept any iterable as an
argument.

Note, the *elem* argument to the `object.__contains__`,
`set.remove`, and `set.discard` methods may be a set.  In this case,
an equivalent frozenset is searched for.

Sets and frozensets are `generic` over the type of their elements.

**See also:**

   For detailed information on thread-safety guarantees for `set`
   objects, see `thread-safety-set`.

---
Source: Python documentation, https://docs.python.org/3/builtins/stdtypes.html. Licence: PSF License 2, examples 0BSD.
