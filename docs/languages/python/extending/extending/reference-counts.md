# Using the C API: Assorted topics: Reference Counts

In languages like C or C++, the programmer is responsible for dynamic allocation
and deallocation of memory on the heap.  In C, this is done using the functions
`malloc` and `free`.  In C++, the operators `new` and
`delete` are used with essentially the same meaning and we'll restrict
the following discussion to the C case.

Every block of memory allocated with `malloc` should eventually be
returned to the pool of available memory by exactly one call to `free`.
It is important to call `free` at the right time.  If a block's address
is forgotten but `free` is not called for it, the memory it occupies
cannot be reused until the program terminates.  This is called a `memory
leak`.  On the other hand, if a program calls `free` for a block and then
continues to use the block, it creates a conflict with reuse of the block
through another `malloc` call.  This is called `using freed memory`.
It has the same bad consequences as referencing uninitialized data --- core
dumps, wrong results, mysterious crashes.

Common causes of memory leaks are unusual paths through the code.  For instance,
a function may allocate a block of memory, do some calculation, and then free
the block again.  Now a change in the requirements for the function may add a
test to the calculation that detects an error condition and can return
prematurely from the function.  It's easy to forget to free the allocated memory
block when taking this premature exit, especially when it is added later to the
code.  Such leaks, once introduced, often go undetected for a long time: the
error exit is taken only in a small fraction of all calls, and most modern
machines have plenty of virtual memory, so the leak only becomes apparent in a
long-running process that uses the leaking function frequently.  Therefore, it's
important to prevent leaks from happening by having a coding convention or
strategy that minimizes this kind of errors.

Since Python makes heavy use of `malloc` and `free`, it needs a
strategy to avoid memory leaks as well as the use of freed memory.  The chosen
method is called `reference counting`.  The principle is simple: every
object contains a counter, which is incremented when a reference to the object
is stored somewhere, and which is decremented when a reference to it is deleted.
When the counter reaches zero, the last reference to the object has been deleted
and the object is freed.

An alternative strategy is called `automatic garbage collection`.
(Sometimes, reference counting is also referred to as a garbage collection
strategy, hence the use of "automatic" to distinguish the two.)  The big
advantage of automatic garbage collection is that the user doesn't need to call
`free` explicitly.  (Another claimed advantage is an improvement in speed
or memory usage --- this is no hard fact however.)  The disadvantage is that for
C, there is no truly portable automatic garbage collector, while reference
counting can be implemented portably (as long as the functions `malloc`
and `free` are available --- which the C Standard guarantees). Maybe some
day a sufficiently portable automatic garbage collector will be available for C.
Until then, we'll have to live with reference counts.

While Python uses the traditional reference counting implementation, it also
offers a cycle detector that works to detect reference cycles.  This allows
applications to not worry about creating direct or indirect circular references;
these are the weakness of garbage collection implemented using only reference
counting.  Reference cycles consist of objects which contain (possibly indirect)
references to themselves, so that each object in the cycle has a reference count
which is non-zero.  Typical reference counting implementations are not able to
reclaim the memory belonging to any objects in a reference cycle, or referenced
from the objects in the cycle, even though there are no further references to
the cycle itself.

The cycle detector is able to detect garbage cycles and can reclaim them.
The `gc` module exposes a way to run the detector (the
`gc.collect` function), as well as configuration
interfaces and the ability to disable the detector at runtime.

### Reference Counting in Python

There are two macros, `Py_INCREF(x)` and `Py_DECREF(x)`, which handle the
incrementing and decrementing of the reference count. `Py_DECREF` also
frees the object when the count reaches zero. For flexibility, it doesn't call
`free` directly --- rather, it makes a call through a function pointer in
the object's `type object`.  For this purpose (and others), every object
also contains a pointer to its type object.

The big question now remains: when to use `Py_INCREF(x)` and `Py_DECREF(x)`?
Let's first introduce some terms.  Nobody "owns" an object; however, you can
`own a reference` to an object.  An object's reference count is now defined
as the number of owned references to it.  The owner of a reference is
responsible for calling `Py_DECREF` when the reference is no longer
needed.  Ownership of a reference can be transferred.  There are three ways to
dispose of an owned reference: pass it on, store it, or call `Py_DECREF`.
Forgetting to dispose of an owned reference creates a memory leak.

It is also possible to `borrow` [#borrow]_ a reference to an object.  The
borrower of a reference should not call `Py_DECREF`.  The borrower must
not hold on to the object longer than the owner from which it was borrowed.
Using a borrowed reference after the owner has disposed of it risks using freed
memory and should be avoided completely [#dont-check-refcount]_.

The advantage of borrowing over owning a reference is that you don't need to
take care of disposing of the reference on all possible paths through the code
--- in other words, with a borrowed reference you don't run the risk of leaking
when a premature exit is taken.  The disadvantage of borrowing over owning is
that there are some subtle situations where in seemingly correct code a borrowed
reference can be used after the owner from which it was borrowed has in fact
disposed of it.

A borrowed reference can be changed into an owned reference by calling
`Py_INCREF`.  This does not affect the status of the owner from which the
reference was borrowed --- it creates a new owned reference, and gives full
owner responsibilities (the new owner must dispose of the reference properly, as
well as the previous owner).

### Ownership Rules

Whenever an object reference is passed into or out of a function, it is part of
the function's interface specification whether ownership is transferred with the
reference or not.

Most functions that return a reference to an object pass on ownership with the
reference.  In particular, all functions whose function it is to create a new
object, such as `PyLong_FromLong` and `Py_BuildValue`, pass
ownership to the receiver.  Even if the object is not actually new, you still
receive ownership of a new reference to that object.  For instance,
`PyLong_FromLong` maintains a cache of popular values and can return a
reference to a cached item.

Many functions that extract objects from other objects also transfer ownership
with the reference, for instance `PyObject_GetAttrString`.  The picture
is less clear, here, however, since a few common routines are exceptions:
`PyTuple_GetItem`, `PyList_GetItem`, `PyDict_GetItem`, and
`PyDict_GetItemString` all return references that you borrow from the
tuple, list or dictionary.

The function `PyImport_AddModule` also returns a borrowed reference, even
though it may actually create the object it returns: this is possible because an
owned reference to the object is stored in `sys.modules`.

When you pass an object reference into another function, in general, the
function borrows the reference from you --- if it needs to store it, it will use
`Py_INCREF` to become an independent owner.  There are exactly two
important exceptions to this rule: `PyTuple_SetItem` and
`PyList_SetItem`.  These functions take over ownership of the item passed
to them --- even if they fail!  (Note that `PyDict_SetItem` and friends
don't take over ownership --- they are "normal.")

When a C function is called from Python, it borrows references to its arguments
from the caller.  The caller owns a reference to the object, so the borrowed
reference's lifetime is guaranteed until the function returns.  Only when such a
borrowed reference must be stored or passed on, it must be turned into an owned
reference by calling `Py_INCREF`.

The object reference returned from a C function that is called from Python must
be an owned reference --- ownership is transferred from the function to its
caller.

### Thin Ice

There are a few situations where seemingly harmless use of a borrowed reference
can lead to problems.  These all have to do with implicit invocations of the
interpreter, which can cause the owner of a reference to dispose of it.

The first and most important case to know about is using `Py_DECREF` on
an unrelated object while borrowing a reference to a list item.  For instance:

```python
void
bug(PyObject *list)
{
    PyObject *item = PyList_GetItem(list, 0);

    PyList_SetItem(list, 1, PyLong_FromLong(0L));
    PyObject_Print(item, stdout, 0); /* BUG! */
}
```

This function first borrows a reference to `list[0]`, then replaces
`list[1]` with the value `0`, and finally prints the borrowed reference.
Looks harmless, right?  But it's not!

Let's follow the control flow into `PyList_SetItem`.  The list owns
references to all its items, so when item 1 is replaced, it has to dispose of
the original item 1.  Now let's suppose the original item 1 was an instance of a
user-defined class, and let's further suppose that the class defined a
`__del__` method.  If this class instance has a reference count of 1,
disposing of it will call its `__del__` method. Internally,
`PyList_SetItem` calls `Py_DECREF` on the replaced item,
which invokes replaced item's corresponding
`PyTypeObject.tp_dealloc` function. During
deallocation, `PyTypeObject.tp_dealloc` calls
`PyTypeObject.tp_finalize`, which is mapped to the
`__del__` method for class instances (see `442`). This entire
sequence happens synchronously within the `PyList_SetItem` call.

Since it is written in Python, the `__del__` method can execute arbitrary
Python code.  Could it perhaps do something to invalidate the reference to
`item` in `bug`?  You bet!  Assuming that the list passed into
`bug` is accessible to the `__del__` method, it could execute a
statement to the effect of `del list[0]`, and assuming this was the last
reference to that object, it would free the memory associated with it, thereby
invalidating `item`.

The solution, once you know the source of the problem, is easy: temporarily
increment the reference count.  The correct version of the function reads:

```python
void
no_bug(PyObject *list)
{
    PyObject *item = PyList_GetItem(list, 0);

    Py_INCREF(item);
    PyList_SetItem(list, 1, PyLong_FromLong(0L));
    PyObject_Print(item, stdout, 0);
    Py_DECREF(item);
}
```

This is a true story.  An older version of Python contained variants of this bug
and someone spent a considerable amount of time in a C debugger to figure out
why his `__del__` methods would fail...

The second case of problems with a borrowed reference is a variant involving
threads.  Normally, multiple threads in the Python interpreter can't get in each
other's way, because there is a `global lock`
protecting Python's entire object space.
However, it is possible to temporarily release this lock using the macro
`Py_BEGIN_ALLOW_THREADS`, and to re-acquire it using
`Py_END_ALLOW_THREADS`.  This is common around blocking I/O calls, to
let other threads use the processor while waiting for the I/O to complete.
Obviously, the following function has the same problem as the previous one:

```python
void
bug(PyObject *list)
{
    PyObject *item = PyList_GetItem(list, 0);
    Py_BEGIN_ALLOW_THREADS
    ...some blocking I/O call...
    Py_END_ALLOW_THREADS
    PyObject_Print(item, stdout, 0); /* BUG! */
}
```

### NULL Pointers

In general, functions that take object references as arguments do not expect you
to pass them `NULL` pointers, and will dump core (or cause later core dumps) if
you do so.  Functions that return object references generally return `NULL` only
to indicate that an exception occurred.  The reason for not testing for `NULL`
arguments is that functions often pass the objects they receive on to other
function --- if each function were to test for `NULL`, there would be a lot of
redundant tests and the code would run more slowly.

It is better to test for `NULL` only at the "source:" when a pointer that may be
`NULL` is received, for example, from `malloc` or from a function that
may raise an exception.

The macros `Py_INCREF` and `Py_DECREF` do not check for `NULL`
pointers --- however, their variants `Py_XINCREF` and `Py_XDECREF`
do.

The macros for checking for a particular object type (`Pytype_Check()`) don't
check for `NULL` pointers --- again, there is much code that calls several of
these in a row to test an object against various different expected types, and
this would generate redundant tests.  There are no variants with `NULL`
checking.

The C function calling mechanism guarantees that the argument list passed to C
functions (`args` in the examples) is never `NULL` --- in fact it guarantees
that it is always a tuple [#old-calling-convention]_.

It is a severe error to ever let a `NULL` pointer "escape" to the Python user.

---
Source: Python documentation, https://docs.python.org/3/extending/extending.html. Licence: PSF License 2, examples 0BSD.
