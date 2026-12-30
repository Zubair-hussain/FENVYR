# Built-in Types: Type Annotation Types --- Generic Alias, Union

The core built-in types for `type annotations` are
`Generic Alias` and `Union`.

### Generic Alias Type

`GenericAlias` objects are generally created by
`subscripting` a class. They are most often used with
`container classes`, such as `list` or
`dict`. For example, `list[int]` is a `GenericAlias` object created
by subscripting the `list` class with the argument `int`.
`GenericAlias` objects are intended primarily for use with
`type annotations`.

**Note:**

   It is generally only possible to subscript a class if the class implements
   the special method `object.__class_getitem__`.

A `GenericAlias` object acts as a proxy for a `generic type`,
implementing *parameterized generics*.

For a container class, the
argument(s) supplied to a `subscription` of the class may
indicate the type(s) of the elements an object contains. For example,
`set[bytes]` can be used in type annotations to signify a `set` in
which all the elements are of type `bytes`.

For a class which defines `object.__class_getitem__` but is not a
container, the argument(s) supplied to a subscription of the class will often
indicate the return type(s) of one or more methods defined on an object. For
example, `regular expressions` can be used on both the `str` data
type and the `bytes` data type:

* If `x = re.search('foo', 'foo')`, `x` will be a
  `re.Match` object where the return values of
  `x.group(0)` and `x[0]` will both be of type `str`. We can
  represent this kind of object in type annotations with the `GenericAlias`
  `re.Match[str]`.

* If `y = re.search(b'bar', b'bar')`, (note the `b` for `bytes`),
  `y` will also be an instance of `re.Match`, but the return
  values of `y.group(0)` and `y[0]` will both be of type
  `bytes`. In type annotations, we would represent this
  variety of `re.Match` objects with `re.Match[bytes]`.

`GenericAlias` objects are instances of the class
`types.GenericAlias`, which can also be used to create `GenericAlias`
objects directly. Specializations of user-defined `generic classes`
may not be instances of `types.GenericAlias`, but they provide similar functionality.

**`T[X, Y, ...]`**

   Creates a `GenericAlias` representing a type `T` parameterized by types
   *X*, *Y*, and more depending on the `T` used.
   For example, a function expecting a `list` containing
   `float` elements:

```python
def average(values: list[float]) -> float:
    return sum(values) / len(values)
```

   Another example for `mapping` objects, using a `dict`, which
   is a generic type expecting two type parameters representing the key type
   and the value type.  In this example, the function expects a `dict` with
   keys of type `str` and values of type `int`:

```python
def send_post_request(url: str, body: dict[str, int]) -> None:
    ...
```

The builtin functions `isinstance` and `issubclass` do not accept
`GenericAlias` types for their second argument:

```python
>>> isinstance([1, 2], list[str])
Traceback (most recent call last):
  File "<stdin>", line 1, in <module>
TypeError: isinstance() argument 2 cannot be a parameterized generic
```

The Python runtime does not enforce `type annotations`.
This extends to generic types and their type parameters. When creating
a container object from a `GenericAlias`, the elements in the container are not checked
against their type. For example, the following code is discouraged, but will
run without errors:

```python
>>> t = list[str]
>>> t([1, 2, 3])
[1, 2, 3]
```

Furthermore, parameterized generics erase type parameters during object
creation:

```python
>>> t = list[str]
>>> type(t)
<class 'types.GenericAlias'>

>>> l = t()
>>> type(l)
<class 'list'>
```

Instances of `GenericAlias` are not classes at runtime, even though they behave like classes (they can be instantiated and subclassed):

```python
>>> import inspect
>>> inspect.isclass(list[int])
False
```

This is true for `user-defined generics` also.

Calling `repr` or `str` on a generic shows the parameterized type:

```python
>>> repr(list[int])
'list[int]'

>>> str(list[int])
'list[int]'
```

The `object.__getitem__` method of generic containers will raise an
exception to disallow mistakes like `dict[str][str]`:

```python
>>> dict[str][str]
Traceback (most recent call last):
  ...
TypeError: dict[str] is not a generic class
```

However, such expressions are valid when `type variables` are
used.  The index must have as many elements as there are type variable items
in the `GenericAlias` object's `genericalias.__args__`.

```python
>>> from typing import TypeVar
>>> Y = TypeVar('Y')
>>> dict[str, Y][int]
dict[str, int]
```

#### Standard Generic Classes

The following standard library classes support parameterized generics. This
list is non-exhaustive.

* `tuple`
* `list`
* `dict`
* `set`
* `frozendict`
* `frozenset`
* `type`
* `asyncio.Future`
* `asyncio.Task`
* `collections.deque`
* `collections.defaultdict`
* `collections.OrderedDict`
* `collections.Counter`
* `collections.ChainMap`
* `collections.abc.Awaitable`
* `collections.abc.Coroutine`
* `collections.abc.AsyncIterable`
* `collections.abc.AsyncIterator`
* `collections.abc.AsyncGenerator`
* `collections.abc.Iterable`
* `collections.abc.Iterator`
* `collections.abc.Generator`
* `collections.abc.Reversible`
* `collections.abc.Container`
* `collections.abc.Collection`
* `collections.abc.Callable`
* `collections.abc.Set`
* `collections.abc.MutableSet`
* `collections.abc.Mapping`
* `collections.abc.MutableMapping`
* `collections.abc.Sequence`
* `collections.abc.MutableSequence`
* `collections.abc.ByteString`
* `collections.abc.MappingView`
* `collections.abc.KeysView`
* `collections.abc.ItemsView`
* `collections.abc.ValuesView`
* `contextlib.AbstractContextManager`
* `contextlib.AbstractAsyncContextManager`
* `dataclasses.Field`
* `functools.cached_property`
* `functools.partialmethod`
* `os.PathLike`
* `queue.LifoQueue`
* `queue.Queue`
* `queue.PriorityQueue`
* `queue.SimpleQueue`
* `re.Pattern`
* `re.Match`
* `shelve.BsdDbShelf`
* `shelve.DbfilenameShelf`
* `shelve.Shelf`
* `types.MappingProxyType`
* `weakref.WeakKeyDictionary`
* `weakref.WeakMethod`
* `weakref.WeakSet`
* `weakref.WeakValueDictionary`

#### Special Attributes of `GenericAlias` objects

All parameterized generics implement special read-only attributes.

**`genericalias.__origin__`**

   This attribute points at the non-parameterized generic class:

```python
>>> list[int].__origin__
<class 'list'>
```

**`genericalias.__args__`**

   This attribute is a `tuple` (possibly of length 1) of generic
   types passed to the original `object.__class_getitem__` of the
   generic class:

```python
>>> dict[str, list[int]].__args__
(<class 'str'>, list[int])
```

**`genericalias.__parameters__`**

   This attribute is a lazily computed tuple (possibly empty) of unique type
   variables found in `__args__`:

```python
>>> from typing import TypeVar

>>> T = TypeVar('T')
>>> list[T].__parameters__
(~T,)
```

   **Note:**
      A `GenericAlias` object with `typing.ParamSpec` parameters may not
      have correct `__parameters__` after substitution because
      `typing.ParamSpec` is intended primarily for static type checking.

**`genericalias.__unpacked__`**

   A boolean that is true if the alias has been unpacked using the
   `*` operator (see `typing.TypeVarTuple`).

   New in version 3.11

**See also:**

   `484` - Type Hints
      Introducing Python's framework for type annotations.

   `585` - Type Hinting Generics In Standard Collections
      Introducing the ability to natively parameterize standard-library
      classes, provided they implement the special class method
      `object.__class_getitem__`.

   `Generics`, `user-defined generics` and `typing.Generic`
      Documentation on how to implement generic classes that can be
      parameterized at runtime and understood by static type-checkers.

New in version 3.9

### Union Type

A union object holds the value of the `|` (bitwise or) operation on
multiple `type objects`.  These types are intended
primarily for `type annotations`. The union type expression
enables cleaner type hinting syntax compared to subscripting `typing.Union`.

**`X | Y | ...`**

   Defines a union object which holds types *X*, *Y*, and so forth. `X | Y`
   means either X or Y.  It is equivalent to `typing.Union[X, Y]`.
   For example, the following function expects an argument of type
   `int` or `float`:

```python
def square(number: int | float) -> int | float:
    return number ** 2
```

   **Note:**

      The `|` operator cannot be used at runtime to define unions where one or
      more members is a forward reference. For example, `int | "Foo"`, where
      `"Foo"` is a reference to a class not yet defined, will fail at
      runtime. For unions which include forward references, present the
      whole expression as a string, e.g. `"int | Foo"`.

**`union_object == other`**

   Union objects can be tested for equality with other union objects.  Details:

   * Unions of unions are flattened:

```python
(int | str) | float == int | str | float
```

   * Redundant types are removed:

```python
int | str | int == int | str
```

   * When comparing unions, the order is ignored:

```python
int | str == str | int
```

   * It creates instances of `typing.Union`:

```python
int | str == typing.Union[int, str]
type(int | str) is typing.Union
```

   * Optional types can be spelled as a union with `None`:

```python
str | None == typing.Optional[str]
```

**`isinstance(obj, union_object)`**

**`issubclass(obj, union_object)`**

   Calls to `isinstance` and `issubclass` are also supported with a
   union object:

```python
>>> isinstance("", int | str)
True
```

   However, `parameterized generics` in
   union objects cannot be checked:

```python
>>> isinstance(1, int | list[int])  # short-circuit evaluation
True
>>> isinstance([1], int | list[int])
Traceback (most recent call last):
  ...
TypeError: isinstance() argument 2 cannot be a parameterized generic
```

The user-exposed type for the union object can be accessed from
`typing.Union` and used for `isinstance` checks:

```python
>>> import typing
>>> isinstance(int | str, typing.Union)
True
>>> typing.Union()
Traceback (most recent call last):
  File "<stdin>", line 1, in <module>
TypeError: cannot create 'typing.Union' instances
```

**Note:**
   The `__or__` method for type objects was added to support the syntax
   `X | Y`.  If a metaclass implements `__or__`, it may override
   the default behavior of creating a union:

```python
>>> class M(type):
...     def __or__(self, other):
...         return "Hello"
...
>>> class C(metaclass=M):
...     pass
...
>>> C | int
'Hello'
>>> int | C
int | C
```

**See also:**

   `604` -- PEP proposing the `X | Y` syntax and the Union type.

New in version 3.10

Changed in version 3.14

   Union objects are now instances of `typing.Union`. Previously, they were instances
   of `types.UnionType`, which remains an alias for `typing.Union`.

---
Source: Python documentation, https://docs.python.org/3/builtins/stdtypes.html. Licence: PSF License 2, examples 0BSD.
