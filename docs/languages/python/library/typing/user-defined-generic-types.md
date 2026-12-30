# typing --- Support for type hints: User-defined generic types

A user-defined class can be defined as a generic class.

```python
from logging import Logger

class LoggedVar[T]:
    def __init__(self, value: T, name: str, logger: Logger) -> None:
        self.name = name
        self.logger = logger
        self.value = value

    def set(self, new: T) -> None:
        self.log('Set ' + repr(self.value))
        self.value = new

    def get(self) -> T:
        self.log('Get ' + repr(self.value))
        return self.value

    def log(self, message: str) -> None:
        self.logger.info('%s: %s', self.name, message)
```

This syntax indicates that the class `LoggedVar` is parameterised around a
single `type variable` `T` . This also makes `T` valid as
a type within the class body.

Generic classes implicitly inherit from `Generic`. For compatibility
with Python 3.11 and lower, it is also possible to inherit explicitly from
`Generic` to indicate a generic class:

```python
from typing import TypeVar, Generic

T = TypeVar('T')

class LoggedVar(Generic[T]):
    ...
```

Generic classes have `object.__class_getitem__` methods, meaning they
can be parameterised at runtime (e.g. `LoggedVar[int]` below):

```python
from collections.abc import Iterable

def zero_all_vars(vars: Iterable[LoggedVar[int]]) -> None:
    for var in vars:
        var.set(0)
```

A generic type can have any number of type variables. All varieties of
`TypeVar` are permissible as parameters for a generic type:

```python
from typing import TypeVar, Generic, Sequence

class WeirdTrio[T, B: Sequence[bytes], S: (int, str)]:
    ...

OldT = TypeVar('OldT', contravariant=True)
OldB = TypeVar('OldB', bound=Sequence[bytes], covariant=True)
OldS = TypeVar('OldS', int, str)

class OldWeirdTrio(Generic[OldT, OldB, OldS]):
    ...
```

Each type variable argument to `Generic` must be distinct.
This is thus invalid:

```python
from typing import TypeVar, Generic
...

class Pair[M, M]:  # SyntaxError
    ...

T = TypeVar('T')

class Pair(Generic[T, T]):   # INVALID
    ...
```

Generic classes can also inherit from other classes:

```python
from collections.abc import Sized

class LinkedList[T](Sized):
    ...
```

When inheriting from generic classes, some type parameters could be fixed:

```python
from collections.abc import Mapping

class MyDict[T](Mapping[str, T]):
    ...
```

In this case `MyDict` has a single parameter, `T`.

Using a generic class without specifying type parameters assumes
`Any` for each position. In the following example, `MyIterable` is
not generic but implicitly inherits from `Iterable[Any]`:

```python
from collections.abc import Iterable

class MyIterable(Iterable): # Same as Iterable[Any]
    ...
```

User-defined generic type aliases are also supported. Examples:

```python
from collections.abc import Iterable

type Response[S] = Iterable[S] | int

# Return type here is same as Iterable[str] | int
def response(query: str) -> Response[str]:
    ...

type Vec[T] = Iterable[tuple[T, T]]

def inproduct[T: (int, float, complex)](v: Vec[T]) -> T: # Same as Iterable[tuple[T, T]]
    return sum(x*y for x, y in v)
```

For backward compatibility, generic type aliases can also be created
through a simple assignment:

```python
from collections.abc import Iterable
from typing import TypeVar

S = TypeVar("S")
Response = Iterable[S] | int
```

Changed in version 3.7
    `Generic` no longer has a custom metaclass.

Changed in version 3.12
   Syntactic support for generics and type aliases is new in version 3.12.
   Previously, generic classes had to explicitly inherit from `Generic`
   or contain a type variable in one of their bases.

User-defined generics for parameter expressions are also supported via parameter
specification variables in the form `[**P]`.  The behavior is consistent
with type variables' described above as parameter specification variables are
treated by the `typing` module as a specialized type variable.  The one exception
to this is that a list of types can be used to substitute a `ParamSpec`:

```python
>>> class Z[T, **P]: ...  # T is a TypeVar; P is a ParamSpec
...
>>> Z[int, [dict, float]]
__main__.Z[int, [dict, float]]
```

Classes generic over a `ParamSpec` can also be created using explicit
inheritance from `Generic`. In this case, `**` is not used:

```python
from typing import ParamSpec, Generic

P = ParamSpec('P')

class Z(Generic[P]):
    ...
```

Another difference between `TypeVar` and `ParamSpec` is that a
generic with only one parameter specification variable will accept
parameter lists in the forms `X[[Type1, Type2, ...]]` and also
`X[Type1, Type2, ...]` for aesthetic reasons.  Internally, the latter is converted
to the former, so the following are equivalent:

```python
>>> class X[**P]: ...
...
>>> X[int, str]
__main__.X[[int, str]]
>>> X[[int, str]]
__main__.X[[int, str]]
```

Note that generics with `ParamSpec` may not have correct
`__parameters__` after substitution in some cases because they
are intended primarily for static type checking.

Changed in version 3.10
   `Generic` can now be parameterized over parameter expressions.
   See `ParamSpec` and `612` for more details.

A user-defined generic class can have ABCs as base classes without a metaclass
conflict. Generic metaclasses are not supported. The outcome of parameterizing
generics is cached, and most types in the `typing` module are `hashable` and
comparable for equality.

---
Source: Python documentation, https://docs.python.org/3/library/typing.html. Licence: PSF License 2, examples 0BSD.
