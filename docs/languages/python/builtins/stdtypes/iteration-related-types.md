# Built-in Types: Iteration-related types

Python supports a concept of iteration over containers.  This is implemented
using two distinct methods; these are used to allow user-defined classes to
support iteration.  Sequences, described below in more detail, always support
the iteration methods.

### Iterables

One method needs to be defined for container objects to provide `iterable`
support:

**`container.__iter__()`**

   Return an `iterator` object.  The object is required to support the
   iterator protocol described below.  If a container supports different types
   of iteration, additional methods can be provided to specifically request
   iterators for those iteration types.  (An example of an object supporting
   multiple forms of iteration would be a tree structure which supports both
   breadth-first and depth-first traversal.)  This method corresponds to the
   `PyTypeObject.tp_iter` slot of the type structure for Python
   objects in the Python/C API.

### Iterators

The iterator objects themselves are required to support the following two
methods, which together form the `iterator protocol`:

**`iterator.__iter__()`**

   Return the `iterator` object itself.  This is required to allow both
   containers and iterators to be used with the `for` and
   `in` statements.  This method corresponds to the
   `PyTypeObject.tp_iter` slot of the type structure for Python
   objects in the Python/C API.

**`iterator.__next__()`**

   Return the next item from the `iterator`.  If there are no further
   items, raise the `StopIteration` exception.  This method corresponds to
   the `PyTypeObject.tp_iternext` slot of the type structure for
   Python objects in the Python/C API.

Python defines several iterator objects to support iteration over general and
specific sequence types, dictionaries, and other more specialized forms.  The
specific types are not important beyond their implementation of the iterator
protocol.

Once an iterator's `iterator.__next__` method raises
`StopIteration`, it must continue to do so on subsequent calls.
Implementations that do not obey this property are deemed broken.

### Generator types

Python's `generators` -- or more precisely,
`generator functions` and
`generator iterators` -- provide a convenient way
to implement the iterator protocol.

A function that contains one or more `yield expressions`
is a `generator function`.
For example:

```python
>>> def generator_function():
...     print("generator starting")
...     yield 123
...     print("generator at line 4")
...     yield 456
...     print("generator ending")
```

Generator functions behave as regular
`user-defined functions`
(for example, they have the same attributes), except that calling a generator
function returns a `generator iterator`:

```python
>>> generator_iterator = generator_function()
>>> generator_iterator
<generator object generator_function at ...>
```

The iterator then allows control over the execution of the underlying function.
Initially, the function is *suspended*.
Execution starts when a `consumer` asks the iterator to produce the next
value, for example using the `next` function (which calls
the generator's `generator.__next__` method).
The execution starts at the beginning of the function body
and proceeds to the first `yield` expression.
The expression after the `yield` keyword is evaluated and returned
to the consumer (here, the caller of `next`):

```python
>>> first_value = next(generator_iterator)
generator starting
>>> print(first_value)
123
```

At this point, execution of the generator function is *suspended* again.
By *suspended*, we mean that all local execution state is retained, including the
current bindings of local variables, the "instruction pointer" (index of
the `yield` expression at which execution is suspended),
the internal evaluation stack, and the state of any exception handling.

When the iterator is asked to produce another value, execution is *resumed*:
the function proceeds from the `yield` expression where it was
suspended and continues until the next `yield` expression
is encountered:

```python
>>> second_value = next(generator_iterator)
generator at line 4
>>> print(second_value)
456
```

If the generator function returns before a `yield` expression is
encountered (either with a `return` statement, or implicitly at the
end of the function), the generator iterator becomes `exhausted`.
All further attempts to get the next value from it will raise
a `StopIteration` exception:

```python
>>> third_value = next(generator_iterator)
Traceback (most recent call last):
  ...
StopIteration
>>> third_value = next(generator_iterator)
Traceback (most recent call last):
  ...
StopIteration
```

Commonly, an iterator is consumed via a `for` loop, which implicitly
calls `next` repeatedly, and handles `StopIteration`:

```python
>>> for value in generator_function():
...     print("value from generator:", value)
generator starting
value from generator: 123
generator at line 4
value from generator: 456
generator ending
```

**Note:**

   In this example, the `generator_function()` call creates a new iterator
   with its own local execution state.
   The exhausted `generator_iterator` from earlier examples is not reused.

One common use for generator functions is implementing the
`object.__iter__` method of custom iterable objects.
For example:

```python
>>> class CardDeck:
...     def __iter__(self):
...         yield 'three of clubs'
...         yield 'ace of hearts'

>>> list(CardDeck())
['three of clubs', 'ace of hearts']
```

**See also:**

   `255` - Simple Generators
      The proposal for adding generators and the `yield` statement to Python.

#### Generator finalization

If a generator iterator is not resumed before it is destroyed
(`garbage collected`),
its `generator.close` method will be called,
raising a `GeneratorExit` at the `yield` expression where the
function is suspended.
If that `yield` expression is in a `try` construct,
pending `finally` clauses execute.

**Admonition:** CPython implementation detail

   In the following example, `iterator` is garbage collected immediately
   after the `del iterator` statement, triggering the `finally` block:

```python
>>> def gen():
...     try:
...         yield 123
...     finally:
...         print('shutting down')
...
>>> iterator = gen()
>>> next(iterator)
123
>>> del iterator
shutting down
```

   On non-CPython implementations, or future versions of CPython,
   garbage collection (and thus printing the message) may happen at any
   later point, or even not at all.

After `generator.close` raises `GeneratorExit`,
the underlying function must not yield.
If it does, `RuntimeError` is raised instead of suspending the function:

```python
>>> def gen():
...     try:
...         yield 123
...     except GeneratorExit:
...         pass  # ignore the exception
...     yield 456
...
>>> iterator = gen()
>>> next(iterator)
123
>>> iterator.close()
Traceback (most recent call last):
File "<python-input-4>", line 1, in <module>
   iterator.close()
   ~~~~~~~~^^
RuntimeError: generator ignored GeneratorExit
```

#### Generator iterator methods

Generator iterators implement the
`iterator protocol`.
Iterating them drives execution of the underlying generator function.

**`generator.__next__()`**

   Starts the execution of a generator function or resumes it at the
   `yield expression` where the function is currently suspended.
   The `yield` expression (if any) evaluates to `None`.
   The execution then continues to the next `yield` expression,
   where the generator is suspended again, and the value of the expression
   after the `yield` keyword is returned to
   `__next__`'s caller.
   If the generator exits without yielding another value,
   `__next__` raises a `StopIteration` exception,
   signalling that iteration has completed.

   This method is normally called implicitly, for example by a `for`
   loop, or by the built-in `next` function.

Generator iterators have a few more methods than generic iterators. These
can be used to control the execution of the underlying generator function:

**`generator.send(value)`**

   "Sends" a value into the generator function: the *value* argument becomes
   the result of the current yield expression.

   Otherwise, this method behaves like `generator.__next__`: it resumes
   the underlying function and either returns the next yielded value or raises
   `StopIteration`.

   When `send` is called to start the generator, it must be called
   with `None` as the argument, because there is no current yield
   expression that could receive the value.

**`generator.throw(value)`**

            generator.throw(type[, value[, traceback]])

   Raises an exception at the point where the generator is currently suspended.

   Otherwise, this method behaves like `generator.__next__`: it resumes
   the underlying function and either returns the next yielded value or raises
   `StopIteration`.
   If the generator function does not catch the passed-in exception, or
   raises a different exception, then that exception propagates to the caller.

   When `throw` is called to start the generator, the generator is
   immediately `exhausted`, the underlying function is not executed,
   and the thrown exception is propagated to `throw`'s caller.

   In typical use, this is called with a single argument, an exception instance,
   similar to the way the `raise` keyword is used.

   For backwards compatibility, however, the second signature is
   supported, following a convention from older versions of Python.
   The *type* argument should be an exception class, and *value*
   should be an exception instance. If the *value* is not provided, the
   *type* constructor is called to get an instance. If *traceback*
   is provided, it is set on the exception, otherwise any existing
   `BaseException.__traceback__` attribute stored in *value* may
   be cleared.

   Changed in version 3.12

      The second signature \(type\[, value\[, traceback\]\]\) is deprecated and
      may be removed in a future version of Python.

**`generator.close()`**

   Raises a `GeneratorExit` exception at the point where the generator
   function is currently suspended (equivalent to calling `throw(GeneratorExit)`).

   Then, if the generator function has already exited (due to an exception or
   normal return), or raises `GeneratorExit` (including by not catching
   the exception), `close` returns `None`.
   If the generator yields a value, a `RuntimeError` is raised.
   If the generator raises any other exception, it is propagated to the caller.
   If a generator returns a value upon being closed, that value is returned
   by `close`.

   When a generator iterator is garbage collected before it has exited,
   `generator.close` is called automatically.

   Changed in version 3.13

      If a generator returns a value upon being closed, the value is returned
      by `close`.
      Previously, it returned `None`.

Calling any of the generator methods (`generator.__next__`,
`generator.send`, `generator.throw`, `generator.close`)
while one of these methods is already executing
raises a `ValueError` exception.

**See also:**

   `342` - Coroutines via Enhanced Generators
      The proposal to add `send`, `throw` and `close`,
      making generators usable as simple coroutines.

#### Asynchronous generator iterators

This subsection describes the methods of an asynchronous generator iterator,
which are used to control the execution of an asynchronous generator function.

**`agen.__anext__()`**

   Returns an `awaitable` which when run starts to execute the
   asynchronous generator function or resumes it at the
   `yield expression` where the function is currently suspended.
   When an asynchronous generator function is resumed with an
   `agen.__anext__` method, the current yield expression always
   evaluates to `None` in the returned awaitable, which when run will
   continue to the next yield expression.
   The value of the expression after the `yield` keyword is the value
   of the `StopIteration` exception raised by the completing coroutine.
   If the asynchronous generator exits without yielding another value, the
   awaitable instead raises a `StopAsyncIteration` exception,
   signalling that the asynchronous iteration has completed.

   This method is normally called implicitly by an `async for` loop,
   or by the built-in `anext` function.

Asynchronous generator-iterators have a few more methods than generic
asynchronous iterators, which can be used to control the execution of
the underlying generator function:

**`agen.asend(value)`**

   Returns an awaitable which, when run, "sends" a value into the underlying
   asynchronous generator function: the *value* argument becomes
   the result of the current yield expression.

   Otherwise, this method behaves like `agen.__anext__`: when the
   returned awaitable runs, it resumes the underlying function and either
   returns the next yielded value as the value of the raised
   `StopIteration`, or raises `StopAsyncIteration`.

   When `asend` is called to start the asynchronous
   generator, it must be called with `None` as the argument,
   because there is no yield expression that could receive the value.

**`agen.athrow(value)`**

            agen.athrow(type[, value[, traceback]])

   Returns an awaitable that, when run, raises an exception at the point where
   the underlying asynchronous generator function is currently suspended.

   Otherwise, this method behaves like `agen.__anext__`: when the
   returned awaitable runs, it resumes the underlying function (with an
   exception raised) and either returns the next yielded value as the value of
   the raised `StopIteration`, or raises `StopAsyncIteration`.
   If the underlying function does not catch the passed-in exception, or
   raises a different exception, then when the awaitable is run, that
   exception propagates to the caller of the awaitable.

   When `agen.athrow` is called to start the generator, the generator
   exits when the awaitable runs (that is, subsequent results from
   `agen.__anext__` will raise `StopAsyncIteration` when run)
   and the thrown exception is propagated to the awaitable's caller.

   In typical use, this is called with a single argument, an exception instance,
   similar to the way the `raise` keyword is used.

   For backwards compatibility, however, the second signature is
   supported.
   An exception instance is created from three arguments in the same way as in
   `generator.throw`.

   Changed in version 3.12

      The second signature \(type\[, value\[, traceback\]\]\) is deprecated and
      may be removed in a future version of Python.

**`agen.aclose()`**

   Returns an awaitable that when run will throw a `GeneratorExit` into
   the underlying asynchronous generator function at the point where it is
   currently suspended (equivalent to calling `athrow(GeneratorExit)`).

   If the asynchronous generator function then exits gracefully, is already
   closed, or raises `GeneratorExit` (by not catching the exception),
   then the returned awaitable will raise a `StopIteration` exception.
   Awaitables returned by subsequent calls to `agen.__anext__`
   or `agen.asend` will raise a `StopAsyncIteration` exception.

   If the asynchronous generator yields a value, a `RuntimeError` is
   raised by the awaitable.
   If the asynchronous generator raises any other exception, that exception
   is propagated to the caller of the awaitable.

   If the asynchronous generator has already exited due to an exception or
   normal exit, then further calls to `aclose` will return an awaitable
   that does nothing.

---
Source: Python documentation, https://docs.python.org/3/builtins/stdtypes.html. Licence: PSF License 2, examples 0BSD.
