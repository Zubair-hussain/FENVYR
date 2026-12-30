# collections.abc --- Abstract Base Classes for Containers: Collections Abstract Base Classes -- Detailed Descriptions

**`Container`**

   ABC for classes that provide the `object.__contains__` method.

**`Hashable`**

   ABC for classes that provide the `object.__hash__` method.

**`Sized`**

   ABC for classes that provide the `object.__len__` method.

**`Callable`**

   ABC for classes that provide the `object.__call__` method.

   See `annotating-callables` for details on how to use
   `Callable` in type annotations.

**`Iterable`**

   ABC for classes that provide the `container.__iter__` method.

   Checking `isinstance(obj, Iterable)` detects classes that are registered
   as `Iterable` or that have an `container.__iter__` method,
   but it does
   not detect classes that iterate with the `object.__getitem__` method.
   The only reliable way to determine whether an object is `iterable`
   is to call `iter(obj)`.

**`Collection`**

   ABC for sized iterable container classes.

   New in version 3.6

**`Iterator`**

   ABC for classes that provide the `iterator.__iter__` and
   `iterator.__next__` methods.  See also the definition of
   `iterator`.

**`Reversible`**

   ABC for iterable classes that also provide the `object.__reversed__`
   method.

   New in version 3.6

**`Generator`**

   ABC for `generator` classes that implement the protocol defined in
   `342` that extends `iterators` with the
   `generator.send`,
   `generator.throw` and `generator.close` methods.

   See `annotating-generators-and-coroutines`
   for details on using `Generator` in type annotations.

   New in version 3.5

**`Sequence`**

           MutableSequence
           ByteString

   ABCs for read-only and mutable `sequences`.

   Implementation note: Some of the mixin methods, such as
   `container.__iter__`, `object.__reversed__`,
   and `sequence.index` make repeated calls to the underlying
   `object.__getitem__` method.
   Consequently, if `object.__getitem__` is implemented with constant
   access speed, the mixin methods will have linear performance;
   however, if the underlying method is linear (as it would be with a
   linked list), the mixins will have quadratic performance and will
   likely need to be overridden.

   **`index(value, start=0, stop=None)`**

      Return first index of *value*.

      Raises `ValueError` if the value is not present.

      Supporting the *start* and *stop* arguments is optional, but recommended.

      Changed in version 3.5
         The `sequence.index` method gained support for
         the *stop* and *start* arguments.

      The `ByteString` ABC has been deprecated.

      Use `isinstance(obj, collections.abc.Buffer)` to test if `obj`
      implements the `buffer protocol` at runtime. For use
      in type annotations, either use `Buffer` or a union that
      explicitly specifies the types your code supports (e.g.,
      `bytes | bytearray | memoryview`).

      `ByteString` was originally intended to be an abstract class that
      would serve as a supertype of both `bytes` and `bytearray`.
      However, since the ABC never had any methods, knowing that an object was
      an instance of `ByteString` never actually told you anything
      useful about the object. Other common buffer types such as
      `memoryview` were also never understood as subtypes of
      `ByteString` (either at runtime or by static type checkers).

      See `PEP 688` for more details.

**`Set`**

           MutableSet

   ABCs for read-only and mutable `sets`.

**`Mapping`**

           MutableMapping

   ABCs for read-only and mutable `mappings`.

**`MappingView`**

           ItemsView
           KeysView
           ValuesView

   ABCs for mapping, items, keys, and values `views`.

**`Awaitable`**

   ABC for `awaitable` objects, which can be used in `await`
   expressions.  Custom implementations must provide the
   `object.__await__` method.

   `Coroutine` objects and instances of the
   `collections.abc.Coroutine` ABC are all instances of this ABC.

   **Note:**
      In CPython, generator-based coroutines (`generators`
      decorated with `types.coroutine`) are
      *awaitables*, even though they do not have an `object.__await__` method.
      Using `isinstance(gencoro, Awaitable)` for them will return `False`.
      Use `inspect.isawaitable` to detect them.

   New in version 3.5

**`Coroutine`**

   ABC for `coroutine` compatible classes.  These implement the
   following methods, defined in `coroutine-objects`:
   `coroutine.send`, `coroutine.throw`, and
   `coroutine.close`.  Custom implementations must also implement
   `object.__await__`.  All `Coroutine` instances are also
   instances of `Awaitable`.

   **Note:**
      In CPython, generator-based coroutines (`generators`
      decorated with `types.coroutine`) are
      *awaitables*, even though they do not have an `object.__await__` method.
      Using `isinstance(gencoro, Coroutine)` for them will return `False`.
      Use `inspect.isawaitable` to detect them.

   See `annotating-generators-and-coroutines`
   for details on using `Coroutine` in type annotations.
   The variance and order of type parameters correspond to those of
   `Generator`.

   New in version 3.5

**`AsyncIterable`**

   ABC for classes that provide an `__aiter__` method.  See also the
   definition of `asynchronous iterable`.

   New in version 3.5

**`AsyncIterator`**

   ABC for classes that provide `__aiter__` and `__anext__`
   methods.  See also the definition of `asynchronous iterator`.

   New in version 3.5

**`AsyncGenerator`**

   ABC for `asynchronous generator` classes that implement the protocol
   defined in `525` and `492`.

   See `annotating-generators-and-coroutines`
   for details on using `AsyncGenerator` in type annotations.

   New in version 3.6

**`Buffer`**

   ABC for classes that provide the `object.__buffer__` method,
   implementing the `buffer protocol`. See `688`.

   New in version 3.12

---
Source: Python documentation, https://docs.python.org/3/library/collections.abc.html. Licence: PSF License 2, examples 0BSD.
