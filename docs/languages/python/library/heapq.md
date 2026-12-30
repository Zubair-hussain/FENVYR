# heapq --- Heap queue algorithm

**`heapq`**

**Source code:** `Lib/heapq.py`

--------------

This module provides an implementation of the heap queue algorithm, also known
as the priority queue algorithm.

Min-heaps are binary trees for which every parent node has a value less than
or equal to any of its children.
We refer to this condition as the heap invariant.

For min-heaps, this implementation uses lists for which
`heap[k] <= heap[2*k+1]` and `heap[k] <= heap[2*k+2]` for all *k* for which
the compared elements exist.  Elements are counted from zero.  The interesting
property of a min-heap is that its smallest element is always the root,
`heap[0]`.

Max-heaps satisfy the reverse invariant: every parent node has a value
*greater* than any of its children.  These are implemented as lists for which
`maxheap[2*k+1] <= maxheap[k]` and `maxheap[2*k+2] <= maxheap[k]` for all
*k* for which the compared elements exist.
The root, `maxheap[0]`, contains the *largest* element;
`heap.sort(reverse=True)` maintains the max-heap invariant.

The `heapq` API differs from textbook heap algorithms in two aspects: (a)
We use zero-based indexing.  This makes the relationship between the index for
a node and the indexes for its children slightly less obvious, but is more
suitable since Python uses zero-based indexing. (b) Textbooks often focus on
max-heaps, due to their suitability for in-place sorting. Our implementation
favors min-heaps as they better correspond to Python `lists`.

These two aspects make it possible to view the heap as a regular Python list
without surprises: `heap[0]` is the smallest item, and `heap.sort()`
maintains the heap invariant!

Like `list.sort`, this implementation uses only the `<` operator
for comparisons, for both min-heaps and max-heaps.

In the API below, and in this documentation, the unqualified term *heap*
generally refers to a min-heap.
The API for max-heaps is named using a `_max`  suffix.

To create a heap, use a list initialized as `[]`, or transform an existing list
into a min-heap or max-heap using the `heapify` or `heapify_max`
functions, respectively.

The following functions are provided for min-heaps:

**`heapify(x)`**

   Transform list *x* into a min-heap, in-place, in linear time.

**`heappush(heap, item)`**

   Push the value *item* onto the *heap*, maintaining the min-heap invariant.

**`heappop(heap)`**

   Pop and return the smallest item from the *heap*, maintaining the min-heap
   invariant.  If the heap is empty, `IndexError` is raised.  To access the
   smallest item without popping it, use `heap[0]`.

**`heappushpop(heap, item)`**

   Push *item* on the heap, then pop and return the smallest item from the
   *heap*.  The combined action runs more efficiently than `heappush`
   followed by a separate call to `heappop`.

**`heapreplace(heap, item)`**

   Pop and return the smallest item from the *heap*, and also push the new *item*.
   The heap size doesn't change. If the heap is empty, `IndexError` is raised.

   This one step operation is more efficient than a `heappop` followed by
   `heappush` and can be more appropriate when using a fixed-size heap.
   The pop/push combination always returns an element from the heap and replaces
   it with *item*.

   The value returned may be larger than the *item* added.  If that isn't
   desired, consider using `heappushpop` instead.  Its push/pop
   combination returns the smaller of the two values, leaving the larger value
   on the heap.

For max-heaps, the following functions are provided:

**`heapify_max(x)`**

   Transform list *x* into a max-heap, in-place, in linear time.

   New in version 3.14

**`heappush_max(heap, item)`**

   Push the value *item* onto the max-heap *heap*, maintaining the max-heap
   invariant.

   New in version 3.14

**`heappop_max(heap)`**

   Pop and return the largest item from the max-heap *heap*, maintaining the
   max-heap invariant.  If the max-heap is empty, `IndexError` is raised.
   To access the largest item without popping it, use `maxheap[0]`.

   New in version 3.14

**`heappushpop_max(heap, item)`**

   Push *item* on the max-heap *heap*, then pop and return the largest item
   from *heap*.
   The combined action runs more efficiently than `heappush_max`
   followed by a separate call to `heappop_max`.

   New in version 3.14

**`heapreplace_max(heap, item)`**

   Pop and return the largest item from the max-heap *heap* and also push the
   new *item*.
   The max-heap size doesn't change. If the max-heap is empty,
   `IndexError` is raised.

   The value returned may be smaller than the *item* added.  Refer to the
   analogous function `heapreplace` for detailed usage notes.

   New in version 3.14

The module also offers three general purpose functions based on heaps.

**`merge(*iterables, key=None, reverse=False)`**

   Merge multiple sorted inputs into a single sorted output (for example, merge
   timestamped entries from multiple log files).  Returns an `iterator`
   over the sorted values.

   Similar to `sorted(itertools.chain(*iterables))` but returns an iterable, does
   not pull the data into memory all at once, and assumes that each of the input
   streams is already sorted (smallest to largest).

   Has two optional arguments which must be specified as keyword arguments.

   *key* specifies a `key function` of one argument that is used to
   extract a comparison key from each input element.  The default value is
   `None` (compare the elements directly).

   *reverse* is a boolean value.  If set to `True`, then the input elements
   are merged as if each comparison were reversed. To achieve behavior similar
   to `sorted(itertools.chain(*iterables), reverse=True)`, all iterables must
   be sorted from largest to smallest.

   Changed in version 3.5
      Added the optional *key* and *reverse* parameters.

**`nlargest(n, iterable, key=None)`**

   Return a list with the *n* largest elements from the dataset defined by
   *iterable*.  *key*, if provided, specifies a function of one argument that is
   used to extract a comparison key from each element in *iterable* (for example,
   `key=str.lower`).  Equivalent to:  ``sorted(iterable, key=key,
   reverse=True)[:n]``.

**`nsmallest(n, iterable, key=None)`**

   Return a list with the *n* smallest elements from the dataset defined by
   *iterable*.  *key*, if provided, specifies a function of one argument that is
   used to extract a comparison key from each element in *iterable* (for example,
   `key=str.lower`).  Equivalent to:  `sorted(iterable, key=key)[:n]`.

The latter two functions perform best for smaller values of *n*.  For larger
values, it is more efficient to use the `sorted` function.  Also, when
`n==1`, it is more efficient to use the built-in `min` and `max`
functions.  If repeated usage of these functions is required, consider turning
the iterable into an actual heap.

---
Source: Python documentation, https://docs.python.org/3/library/heapq.html. Licence: PSF License 2, examples 0BSD.
