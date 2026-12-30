# Data Structures: More on Lists

The `list` data type has some more methods. Here are all
of the methods of list objects:

**`list.append(value, /)`**

   Add an item to the end of the list.  Similar to `a[len(a):] = [x]`.

**`list.extend(iterable, /)`**

   Extend the list by appending all the items from the iterable.  Similar to
   `a[len(a):] = iterable`.

**`list.insert(index, value, /)`**

   Insert an item at a given position.  The first argument is the index of the
   element before which to insert, so `a.insert(0, x)` inserts at the front of
   the list, and `a.insert(len(a), x)` is equivalent to `a.append(x)`.

**`list.remove(value, /)`**

   Remove the first item from the list whose value is equal to *value*.  It raises a
   `ValueError` if there is no such item.

**`list.pop(index=-1, /)`**

   Remove the item at the given position in the list, and return it.  If no index
   is specified, `a.pop()` removes and returns the last item in the list.
   It raises an `IndexError` if the list is empty or the index is
   outside the list range.

**`list.clear()`**

   Remove all items from the list.  Similar to `del a[:]`.

**`list.index(value[, start[, stop]])`**

   Return zero-based index of the first occurrence of *value* in the list.
   Raises a `ValueError` if there is no such item.

   The optional arguments *start* and *end* are interpreted as in the slice
   notation and are used to limit the search to a particular subsequence of
   the list.  The returned index is computed relative to the beginning of the full
   sequence rather than the *start* argument.

**`list.count(value, /)`**

   Return the number of times *value* appears in the list.

**`list.sort(*, key=None, reverse=False)`**

   Sort the items of the list in place (the arguments can be used for sort
   customization, see `sorted` for their explanation).

**`list.reverse()`**

   Reverse the elements of the list in place.

**`list.copy()`**

   Return a shallow copy of the list.  Similar to `a[:]`.

An example that uses most of the list methods:

```python
>>> fruits = ['orange', 'apple', 'pear', 'banana', 'kiwi', 'apple', 'banana']
>>> fruits.count('apple')
2
>>> fruits.count('tangerine')
0
>>> fruits.index('banana')
3
>>> fruits.index('banana', 4)  # Find next banana starting at position 4
6
>>> fruits.reverse()
>>> fruits
['banana', 'apple', 'kiwi', 'banana', 'pear', 'apple', 'orange']
>>> fruits.append('grape')
>>> fruits
['banana', 'apple', 'kiwi', 'banana', 'pear', 'apple', 'orange', 'grape']
>>> fruits.sort()
>>> fruits
['apple', 'apple', 'banana', 'banana', 'grape', 'kiwi', 'orange', 'pear']
>>> fruits.pop()
'pear'
```

You might have noticed that methods like `insert`, `remove` or `sort` that
only modify the list have no return value printed -- they return the default
`None`. [#]_  This is a design principle for all mutable data structures in
Python.

Another thing you might notice is that not all data can be sorted or
compared.  For instance, `[None, 'hello', 10]` doesn't sort because
integers can't be compared to strings and `None` can't be compared to
other types.  Also, there are some types that don't have a defined
ordering relation.  For example, `3+4j < 5+7j` isn't a valid
comparison.

### Using Lists as Stacks

The list methods make it very easy to use a list as a stack, where the last
element added is the first element retrieved ("last-in, first-out").  To add an
item to the top of the stack, use `list.append`.  To retrieve an item from the
top of the stack, use `list.pop` without an explicit index.  For example:

```python
>>> stack = [3, 4, 5]
>>> stack.append(6)
>>> stack.append(7)
>>> stack
[3, 4, 5, 6, 7]
>>> stack.pop()
7
>>> stack
[3, 4, 5, 6]
>>> stack.pop()
6
>>> stack.pop()
5
>>> stack
[3, 4]
```

### Using Lists as Queues

It is also possible to use a list as a queue, where the first element added is
the first element retrieved ("first-in, first-out"); however, lists are not
efficient for this purpose.  While appends and pops from the end of list are
fast, doing inserts or pops from the beginning of a list is slow (because all
of the other elements have to be shifted by one).  See
`time-complexity` for more information.

To implement a queue, use `collections.deque` which was designed to
have fast appends and pops from both ends.  For example:

```python
>>> from collections import deque
>>> queue = deque(["Eric", "John", "Michael"])
>>> queue.append("Terry")           # Terry arrives
>>> queue.append("Graham")          # Graham arrives
>>> queue.popleft()                 # The first to arrive now leaves
'Eric'
>>> queue.popleft()                 # The second to arrive now leaves
'John'
>>> queue                           # Remaining queue in order of arrival
deque(['Michael', 'Terry', 'Graham'])
```

### List Comprehensions

List comprehensions provide a concise way to create lists.
Common applications are to make new lists where each element is the result of
some operations applied to each member of another sequence or iterable, or to
create a subsequence of those elements that satisfy a certain condition.

For example, assume we want to create a list of squares, like:

```python
>>> squares = []
>>> for x in range(10):
...     squares.append(x**2)
...
>>> squares
[0, 1, 4, 9, 16, 25, 36, 49, 64, 81]
```

Note that this creates (or overwrites) a variable named `x` that still exists
after the loop completes.  We can calculate the list of squares without any
side effects using:

```python
squares = list(map(lambda x: x**2, range(10)))
```

or, equivalently:

```python
squares = [x**2 for x in range(10)]
```

which is more concise and readable.

A list comprehension consists of brackets containing an expression followed
by a `for` clause, then zero or more `for` or `if`
clauses.  The result will be a new list resulting from evaluating the expression
in the context of the `for` and `if` clauses which follow it.
For example, this listcomp combines the elements of two lists if they are not
equal:

```python
>>> [(x, y) for x in [1,2,3] for y in [3,1,4] if x != y]
[(1, 3), (1, 4), (2, 3), (2, 1), (2, 4), (3, 1), (3, 4)]
```

and it's equivalent to:

```python
>>> combs = []
>>> for x in [1,2,3]:
...     for y in [3,1,4]:
...         if x != y:
...             combs.append((x, y))
...
>>> combs
[(1, 3), (1, 4), (2, 3), (2, 1), (2, 4), (3, 1), (3, 4)]
```

Note how the order of the `for` and `if` statements is the
same in both these snippets.

If the expression is a tuple (e.g. the `(x, y)` in the previous example),
it must be parenthesized.

```python
>>> vec = [-4, -2, 0, 2, 4]
>>> # create a new list with the values doubled
>>> [x*2 for x in vec]
[-8, -4, 0, 4, 8]
>>> # filter the list to exclude negative numbers
>>> [x for x in vec if x >= 0]
[0, 2, 4]
>>> # apply a function to all the elements
>>> [abs(x) for x in vec]
[4, 2, 0, 2, 4]
>>> # call a method on each element
>>> freshfruit = ['  banana', '  loganberry ', 'passion fruit  ']
>>> [weapon.strip() for weapon in freshfruit]
['banana', 'loganberry', 'passion fruit']
>>> # create a list of 2-tuples like (number, square)
>>> [(x, x**2) for x in range(6)]
[(0, 0), (1, 1), (2, 4), (3, 9), (4, 16), (5, 25)]
>>> # the tuple must be parenthesized, otherwise an error is raised
>>> [x, x**2 for x in range(6)]
  File "<stdin>", line 1
    [x, x**2 for x in range(6)]
     ^^^^^^^
SyntaxError: did you forget parentheses around the comprehension target?
>>> # flatten a list using a listcomp with two 'for'
>>> vec = [[1,2,3], [4,5,6], [7,8,9]]
>>> [num for elem in vec for num in elem]
[1, 2, 3, 4, 5, 6, 7, 8, 9]
```

List comprehensions can contain complex expressions and nested functions:

```python
>>> from math import pi
>>> [str(round(pi, i)) for i in range(1, 6)]
['3.1', '3.14', '3.142', '3.1416', '3.14159']
```

### Nested List Comprehensions

The initial expression in a list comprehension can be any arbitrary expression,
including another list comprehension.

Consider the following example of a 3x4 matrix implemented as a list of
3 lists of length 4:

```python
>>> matrix = [
...     [1, 2, 3, 4],
...     [5, 6, 7, 8],
...     [9, 10, 11, 12],
... ]
```

The following list comprehension will transpose rows and columns:

```python
>>> [[row[i] for row in matrix] for i in range(4)]
[[1, 5, 9], [2, 6, 10], [3, 7, 11], [4, 8, 12]]
```

As we saw in the previous section, the inner list comprehension is evaluated in
the context of the `for` that follows it, so this example is
equivalent to:

```python
>>> transposed = []
>>> for i in range(4):
...     transposed.append([row[i] for row in matrix])
...
>>> transposed
[[1, 5, 9], [2, 6, 10], [3, 7, 11], [4, 8, 12]]
```

which, in turn, is the same as:

```python
>>> transposed = []
>>> for i in range(4):
...     # the following 3 lines implement the nested listcomp
...     transposed_row = []
...     for row in matrix:
...         transposed_row.append(row[i])
...     transposed.append(transposed_row)
...
>>> transposed
[[1, 5, 9], [2, 6, 10], [3, 7, 11], [4, 8, 12]]
```

In the real world, you should prefer built-in functions to complex flow statements.
The `zip` function would do a great job for this use case:

```python
>>> list(zip(*matrix))
[(1, 5, 9), (2, 6, 10), (3, 7, 11), (4, 8, 12)]
```

See `tut-unpacking-arguments` for details on the asterisk in this line.

### Unpacking in Lists and List Comprehensions

The section on `tut-unpacking-arguments` describes the use of `*` to
"unpack" the elements of an iterable object, providing each one separately as
an argument to a function.  Unpacking can also be used in other contexts, for
example, when creating lists.  When specifying elements of a list, prefixing an
expression by a `*` will unpack the result of that expression, adding each of
its elements to the list we're creating:

```python
>>> x = [1, 2, 3]
>>> [0, *x, 4, 5, 6]
[0, 1, 2, 3, 4, 5, 6]
```

This only works if the expression following the `*` evaluates to an iterable
object; trying to unpack a non-iterable object will raise an exception:

```python
>>> x = 1
>>> [0, *x, 2, 3, 4]
Traceback (most recent call last):
  File "<python-input-1>", line 1, in <module>
    [0, *x, 2, 3, 4]
TypeError: Value after * must be an iterable, not int
```

Unpacking can also be used in list comprehensions, as a way to build a new list
representing the concatenation of an arbitrary number of iterables:

```python
>>> x = [[1, 2, 3], [4, 5, 6], [], [7], [8, 9]]
>>> [*element for element in x]
[1, 2, 3, 4, 5, 6, 7, 8, 9]
```

Note that the effect is that each element from `x` is unpacked.  This works
for arbitrary iterable objects, not just lists:

```python
>>> x = [[1, 2, 3], 'cat', {'spam': 'eggs'}]
>>> [*element for element in x]
[1, 2, 3, 'c', 'a', 't', 'spam']
```

But if the objects in `x` are not iterable, this expression would again raise
an exception.

---
Source: Python documentation, https://docs.python.org/3/tutorial/datastructures.html. Licence: PSF License 2, examples 0BSD.
