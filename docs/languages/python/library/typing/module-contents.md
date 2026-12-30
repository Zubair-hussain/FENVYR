# typing --- Support for type hints: Module contents

The `typing` module defines the following classes, functions and decorators.

### Special typing primitives

#### Special types

These can be used as types in annotations. They do not support subscription
using `[]`.

**`Any`**

   Special type indicating an unconstrained type.

   * Every type is assignable to `Any`.
   * `Any` is assignable to every type.

   Changed in version 3.11
      `Any` can now be used as a base class. This can be useful for
      avoiding type checker errors with classes that can duck type anywhere or
      are highly dynamic.

**`AnyStr`**

   A `constrained type variable`.

   Definition:

```python
AnyStr = TypeVar('AnyStr', str, bytes)
```

   `AnyStr` is meant to be used for functions that may accept `str` or
   `bytes` arguments but cannot allow the two to mix.

   For example:

```python
def concat(a: AnyStr, b: AnyStr) -> AnyStr:
    return a + b

concat("foo", "bar")    # OK, output has type 'str'
concat(b"foo", b"bar")  # OK, output has type 'bytes'
concat("foo", b"bar")   # Error, cannot mix str and bytes
```

   Note that, despite its name, `AnyStr` has nothing to do with the
   `Any` type, nor does it mean "any string". In particular, `AnyStr`
   and `str | bytes` are different from each other and have different use
   cases:

```python
# Invalid use of AnyStr:
# The type variable is used only once in the function signature,
# so cannot be "solved" by the type checker
def greet_bad(cond: bool) -> AnyStr:
    return "hi there!" if cond else b"greetings!"

# The better way of annotating this function:
def greet_proper(cond: bool) -> str | bytes:
    return "hi there!" if cond else b"greetings!"
```

      Deprecated in favor of the new `type parameter syntax`.
      Use `class A[T: (str, bytes)]: ...` instead of importing `AnyStr`. See
      `695` for more details.

      Since Python 3.16, `AnyStr` is removed from `typing.__all__`, and
      deprecation warnings are emitted at runtime when it is accessed or
      imported from `typing`. `AnyStr` will be removed from `typing`
      in Python 3.21.

**`LiteralString`**

   Special type that includes only literal strings.

   Any string
   literal is compatible with `LiteralString`, as is another
   `LiteralString`. However, an object typed as just `str` is not.
   A string created by composing `LiteralString`-typed objects
   is also acceptable as a `LiteralString`.

   Example:

```python
def run_query(sql: LiteralString) -> None:
    ...

def caller(arbitrary_string: str, literal_string: LiteralString) -> None:
    run_query("SELECT * FROM students")  # OK
    run_query(literal_string)  # OK
    run_query("SELECT * FROM " + literal_string)  # OK
    run_query(arbitrary_string)  # type checker error
    run_query(  # type checker error
        f"SELECT * FROM students WHERE name = {arbitrary_string}"
    )
```

   `LiteralString` is useful for sensitive APIs where arbitrary user-generated
   strings could generate problems. For example, the two cases above
   that generate type checker errors could be vulnerable to an SQL
   injection attack.

   See `675` for more details.

   New in version 3.11

**`Never`**

          NoReturn

   `Never` and `NoReturn` represent the
   [bottom type](https://en.wikipedia.org/wiki/Bottom_type),
   a type that has no members.

   They can be used to indicate that a function never returns,
   such as `sys.exit`:

```python
from typing import Never  # or NoReturn

def stop() -> Never:
    raise RuntimeError('no way')
```

   Or to define a function that should never be
   called, as there are no valid arguments, such as
   `assert_never`:

```python
from typing import Never  # or NoReturn

def never_call_me(arg: Never) -> None:
    pass

def int_or_str(arg: int | str) -> None:
    never_call_me(arg)  # type checker error
    match arg:
        case int():
            print("It's an int")
        case str():
            print("It's a str")
        case _:
            never_call_me(arg)  # OK, arg is of type Never (or NoReturn)
```

   `Never` and `NoReturn` have the same meaning in the type system
   and static type checkers treat both equivalently.

   New in version 3.6.2

      Added `NoReturn`.

   New in version 3.11

      Added `Never`.

**`Self`**

   Special type to represent the current enclosed class.

   For example:

```python
from typing import Self, reveal_type

class Foo:
    def return_self(self) -> Self:
        ...
        return self

class SubclassOfFoo(Foo): pass

reveal_type(Foo().return_self())  # Revealed type is "Foo"
reveal_type(SubclassOfFoo().return_self())  # Revealed type is "SubclassOfFoo"
```

   This annotation is semantically equivalent to the following,
   albeit in a more succinct fashion:

```python
from typing import TypeVar

Self = TypeVar("Self", bound="Foo")

class Foo:
    def return_self(self: Self) -> Self:
        ...
        return self
```

   In general, if something returns `self`, as in the above examples, you
   should use `Self` as the return annotation. If `Foo.return_self` was
   annotated as returning `"Foo"`, then the type checker would infer the
   object returned from `SubclassOfFoo.return_self` as being of type `Foo`
   rather than `SubclassOfFoo`.

   Other common use cases include:

   - `classmethod`\s that are used as alternative constructors and return instances
     of the `cls` parameter.
   - Annotating an `object.__enter__` method which returns self.

   You should not use `Self` as the return annotation if the method is not
   guaranteed to return an instance of a subclass when the class is
   subclassed:

```python
class Eggs:
    # Self would be an incorrect return annotation here,
    # as the object returned is always an instance of Eggs,
    # even in subclasses
    def returns_eggs(self) -> "Eggs":
        return Eggs()
```

   See `673` for more details.

   New in version 3.11

**`TypeAlias`**

   Special annotation for explicitly declaring a `type alias`.

   For example:

```python
from typing import TypeAlias

Factors: TypeAlias = list[int]
```

   `TypeAlias` is particularly useful on older Python versions for annotating
   aliases that make use of forward references, as it can be hard for type
   checkers to distinguish these from normal variable assignments:

```python
from typing import Generic, TypeAlias, TypeVar

T = TypeVar("T")

# "Box" does not exist yet,
# so we have to use quotes for the forward reference on Python <3.12.
# Using ``TypeAlias`` tells the type checker that this is a type alias declaration,
# not a variable assignment to a string.
BoxOfStrings: TypeAlias = "Box[str]"

class Box(Generic[T]):
    @classmethod
    def make_box_of_strings(cls) -> BoxOfStrings: ...
```

   See `613` for more details.

   New in version 3.10

   Deprecated since version 3.12
      `TypeAlias` is deprecated in favor of the `type` statement,
      which creates instances of `TypeAliasType`
      and which natively supports forward references.
      Note that while `TypeAlias` and `TypeAliasType` serve
      similar purposes and have similar names, they are distinct and the
      latter is not the type of the former.
      Removal of `TypeAlias` is not currently planned, but users
      are encouraged to migrate to `type` statements.

#### Special forms

These can be used as types in annotations. They all support subscription using
`[]`, but each has a unique syntax.

**`Union`**

   Union type; `Union[X, Y]` is equivalent to `X | Y` and means either X or Y.

   To define a union, use e.g. `Union[int, str]` or the shorthand `int | str`. Using that shorthand is recommended. Details:

   * The arguments must be types and there must be at least one.

   * Unions of unions are flattened, e.g.:

```python
  Union[Union[int, str], float] == Union[int, str, float]

However, this does not apply to unions referenced through a type
alias, to avoid forcing evaluation of the underlying :class:`TypeAliasType`::

  type A = Union[int, str]
  Union[A, float] != Union[int, str, float]
```

   * Unions of a single argument vanish, e.g.:

```python
Union[int] == int  # The constructor actually returns int
```

   * Redundant arguments are skipped, e.g.:

```python
Union[int, str, int] == Union[int, str] == int | str
```

   * When comparing unions, the argument order is ignored, e.g.:

```python
Union[int, str] == Union[str, int]
```

   * You cannot subclass or instantiate a `Union`.

   * You cannot write `Union[X][Y]`.

   Changed in version 3.7
      Don't remove explicit subclasses from unions at runtime.

   Changed in version 3.10
      Unions can now be written as `X | Y`. See
      `union type expressions`.

   Changed in version 3.14
      `types.UnionType` is now an alias for `Union`, and both
      `Union[int, str]` and `int | str` create instances of the same class.
      To check whether an object is a `Union` at runtime, use
      `isinstance(obj, Union)`. For compatibility with earlier versions of
      Python, use
      `get_origin(obj) is typing.Union or get_origin(obj) is types.UnionType`.

**`Optional`**

   `Optional[X]` is equivalent to `X | None` (or `Union[X, None]`).

   Note that this is not the same concept as an optional argument,
   which is one that has a default.  An optional argument with a
   default does not require the `Optional` qualifier on its type
   annotation just because it is optional. For example:

```python
def foo(arg: int = 0) -> None:
    ...
```

   On the other hand, if an explicit value of `None` is allowed, the
   use of `Optional` is appropriate, whether the argument is optional
   or not. For example:

```python
def foo(arg: Optional[int] = None) -> None:
    ...
```

   Changed in version 3.10
      Optional can now be written as `X | None`. See
      `union type expressions`.

**`Concatenate`**

   Special form for annotating higher-order functions.

   `Concatenate` can be used in conjunction with `Callable` and
   `ParamSpec` to annotate a higher-order callable which adds, removes,
   or transforms parameters of another
   callable.  Usage is in the form
   `Concatenate[Arg1Type, Arg2Type, ..., ParamSpecVariable]`. `Concatenate`
   is valid when used in `Callable` type hints
   and when instantiating user-defined generic classes with `ParamSpec` parameters.
   The last parameter to `Concatenate` must be a `ParamSpec` or
   ellipsis (`...`).

   For example, to annotate a decorator `with_lock` which provides a
   `threading.Lock` to the decorated function,  `Concatenate` can be
   used to indicate that `with_lock` expects a callable which takes in a
   `Lock` as the first argument, and returns a callable with a different type
   signature.  In this case, the `ParamSpec` indicates that the returned
   callable's parameter types are dependent on the parameter types of the
   callable being passed in:

```python
from collections.abc import Callable
from threading import Lock
from typing import Concatenate

# Use this lock to ensure that only one thread is executing a function
# at any time.
my_lock = Lock()

def with_lock[**P, R](f: Callable[Concatenate[Lock, P], R]) -> Callable[P, R]:
    '''A type-safe decorator which provides a lock.'''
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        # Provide the lock as the first argument.
        return f(my_lock, *args, **kwargs)
    return inner

@with_lock
def sum_threadsafe(lock: Lock, numbers: list[float]) -> float:
    '''Add a list of numbers together in a thread-safe manner.'''
    with lock:
        return sum(numbers)

# We don't need to pass in the lock ourselves thanks to the decorator.
sum_threadsafe([1.1, 2.2, 3.3])
```

   New in version 3.10

   **See also:**

      * `612` -- Parameter Specification Variables (the PEP which introduced
        `ParamSpec` and `Concatenate`)
      * `ParamSpec`
      * `annotating-callables`

**`Literal`**

   Special typing form to define "literal types".

   `Literal` can be used to indicate to type checkers that the
   annotated object has a value equivalent to one of the
   provided literals.

   For example:

```python
def validate_simple(data: Any) -> Literal[True]:  # always returns True
    ...

type Mode = Literal['r', 'rb', 'w', 'wb']
def open_helper(file: str, mode: Mode) -> str:
    ...

open_helper('/some/path', 'r')      # Passes type check
open_helper('/other/path', 'typo')  # Error in type checker
```

   `Literal[...]` cannot be subclassed. At runtime, an arbitrary value
   is allowed as type argument to `Literal[...]`, but type checkers may
   impose restrictions. See `586` for more details about literal types.

   Additional details:

   * The arguments must be literal values and there must be at least one.

   * Nested `Literal` types are flattened, e.g.:

```python
 assert Literal[Literal[1, 2], 3] == Literal[1, 2, 3]

However, this does not apply to ``Literal`` types referenced through a type
alias, to avoid forcing evaluation of the underlying :class:`TypeAliasType`::

 type A = Literal[1, 2]
 assert Literal[A, 3] != Literal[1, 2, 3]
```

   * Redundant arguments are skipped, e.g.:

```python
assert Literal[1, 2, 1] == Literal[1, 2]
```

   * When comparing literals, the argument order is ignored, e.g.:

```python
assert Literal[1, 2] == Literal[2, 1]
```

   * You cannot subclass or instantiate a `Literal`.

   * You cannot write `Literal[X][Y]`.

   New in version 3.8

   Changed in version 3.9.1
      `Literal` now de-duplicates parameters.  Equality comparisons of
      `Literal` objects are no longer order dependent. `Literal` objects
      will now raise a `TypeError` exception during equality comparisons
      if one of their parameters are not `hashable`.

**`ClassVar`**

   Special type construct to mark class variables.

   As introduced in `526`, a variable annotation wrapped in ClassVar
   indicates that a given attribute is intended to be used as a class variable
   and should not be set on instances of that class. Usage:

```python
class Starship:
    stats: ClassVar[dict[str, int]] = {} # class variable
    damage: int = 10                     # instance variable
```

   `ClassVar` accepts only types and cannot be further subscribed.

   `ClassVar` is not a class itself, and cannot
   be used with `isinstance` or `issubclass`.
   `ClassVar` does not change Python runtime behavior, but
   it can be used by static type checkers. For example, a type checker
   might flag the following code as an error:

```python
enterprise_d = Starship(3000)
enterprise_d.stats = {} # Error, setting class variable on instance
Starship.stats = {}     # This is OK
```

   New in version 3.5.3

   Changed in version 3.13

      `ClassVar` can now be nested in `Final` and vice versa.

**`Final`**

   Special typing construct to indicate final names to type checkers.

   Final names cannot be reassigned in any scope. Final names declared in class
   scopes cannot be overridden in subclasses.

   For example:

```python
MAX_SIZE: Final = 9000
MAX_SIZE += 1  # Error reported by type checker

class Connection:
    TIMEOUT: Final[int] = 10

class FastConnector(Connection):
    TIMEOUT = 1  # Error reported by type checker
```

   There is no runtime checking of these properties. See `591` for
   more details.

   New in version 3.8

   Changed in version 3.13

      `Final` can now be nested in `ClassVar` and vice versa.

**`Required`**

   Special typing construct to mark a `TypedDict` key as required.

   This is mainly useful for `total=False` TypedDicts. See `TypedDict`
   and `655` for more details.

   New in version 3.11

**`NotRequired`**

   Special typing construct to mark a `TypedDict` key as potentially
   missing.

   See `TypedDict` and `655` for more details.

   New in version 3.11

**`ReadOnly`**

   A special typing construct to mark an item of a `TypedDict` as read-only.

   For example:

```python
class Movie(TypedDict):
   title: ReadOnly[str]
   year: int

def mutate_movie(m: Movie) -> None:
   m["year"] = 1999  # allowed
   m["title"] = "The Matrix"  # type checker error
```

   There is no runtime checking for this property.

   See `TypedDict` and `705` for more details.

   New in version 3.13

**`Annotated`**

   Special typing form to add context-specific metadata to an annotation.

   Add metadata `x` to a given type `T` by using the annotation
   `Annotated[T, x]`. Metadata added using `Annotated` can be used by
   static analysis tools or at runtime. At runtime, the metadata is stored
   in a `__metadata__` attribute.

   If a library or tool encounters an annotation `Annotated[T, x]` and has
   no special logic for the metadata, it should ignore the metadata and simply
   treat the annotation as `T`. As such, `Annotated` can be useful for code
   that wants to use annotations for purposes outside Python's static typing
   system.

   Using `Annotated[T, x]` as an annotation still allows for static
   typechecking of `T`, as type checkers will simply ignore the metadata `x`.
   In this way, `Annotated` differs from the
   `no_type_check` decorator, which can also be used for
   adding annotations outside the scope of the typing system, but
   completely disables typechecking for a function or class.

   The responsibility of how to interpret the metadata
   lies with the tool or library encountering an
   `Annotated` annotation. A tool or library encountering an `Annotated` type
   can scan through the metadata elements to determine if they are of interest
   (e.g., using `isinstance`).

   **`Annotated[<type>, <metadata>]`**

   Here is an example of how you might use `Annotated` to add metadata to
   type annotations if you were doing range analysis:

```python
@dataclass
class ValueRange:
    lo: int
    hi: int

T1 = Annotated[int, ValueRange(-10, 5)]
T2 = Annotated[T1, ValueRange(-20, 3)]
```

   The first argument to `Annotated` must be a valid type. Multiple metadata
   elements can be supplied as `Annotated` supports variadic arguments. The
   order of the metadata elements is preserved and matters for equality checks:

```python
@dataclass
class ctype:
     kind: str

a1 = Annotated[int, ValueRange(3, 10), ctype("char")]
a2 = Annotated[int, ctype("char"), ValueRange(3, 10)]

assert a1 != a2  # Order matters
```

   It is up to the tool consuming the annotations to decide whether the
   client is allowed to add multiple metadata elements to one annotation and how to
   merge those annotations.

   Nested `Annotated` types are flattened. The order of the metadata elements
   starts with the innermost annotation:

```python
assert Annotated[Annotated[int, ValueRange(3, 10)], ctype("char")] == Annotated[
    int, ValueRange(3, 10), ctype("char")
]
```

   However, this does not apply to `Annotated` types referenced through a type
   alias, to avoid forcing evaluation of the underlying `TypeAliasType`:

```python
type From3To10[T] = Annotated[T, ValueRange(3, 10)]
assert Annotated[From3To10[int], ctype("char")] != Annotated[
   int, ValueRange(3, 10), ctype("char")
]
```

   Duplicated metadata elements are not removed:

```python
assert Annotated[int, ValueRange(3, 10)] != Annotated[
    int, ValueRange(3, 10), ValueRange(3, 10)
]
```

   `Annotated` can be used with nested and generic aliases:

```python
@dataclass
class MaxLen:
    value: int

type Vec[T] = Annotated[list[tuple[T, T]], MaxLen(10)]

# When used in a type annotation, a type checker will treat "V" the same as
# ``Annotated[list[tuple[int, int]], MaxLen(10)]``:
type V = Vec[int]
```

   `Annotated` cannot be used with an unpacked `TypeVarTuple`:

```python
type Variadic[*Ts] = Annotated[*Ts, Ann1] = Annotated[T1, T2, T3, ..., Ann1]  # NOT valid
```

   where `T1`, `T2`, ... are `TypeVars`. This is invalid as
   only one type should be passed to Annotated.

   By default, `get_type_hints` strips the metadata from annotations.
   Pass `include_extras=True` to have the metadata preserved:

```python
>>> from typing import Annotated, get_type_hints
>>> def func(x: Annotated[int, "metadata"]) -> None: pass
...
>>> get_type_hints(func)
{'x': <class 'int'>, 'return': <class 'NoneType'>}
>>> get_type_hints(func, include_extras=True)
{'x': typing.Annotated[int, 'metadata'], 'return': <class 'NoneType'>}
```

   At runtime, the metadata associated with an `Annotated` type can be
   retrieved via the `__metadata__` attribute:

```python
>>> from typing import Annotated
>>> X = Annotated[int, "very", "important", "metadata"]
>>> X
typing.Annotated[int, 'very', 'important', 'metadata']
>>> X.__metadata__
('very', 'important', 'metadata')
```

   If you want to retrieve the original type wrapped by `Annotated`, use the
   `__origin__` attribute:

```python
>>> from typing import Annotated, get_origin
>>> Password = Annotated[str, "secret"]
>>> Password.__origin__
<class 'str'>
```

   Note that using `get_origin` will return `Annotated` itself:

```python
>>> get_origin(Password)
typing.Annotated
```

   **See also:**

      `593` - Flexible function and variable annotations
         The PEP introducing `Annotated` to the standard library.

   New in version 3.9

**`TypeForm`**

   A special form representing the value that results from evaluating a
   type expression.

   This value encodes the information supplied in the type expression, and
   it represents the type described by that type expression.

   When used in a type expression, `TypeForm` describes a set of type form
   objects. It accepts a single type argument, which must be a valid type
   expression. `TypeForm[T]` describes the set of all type form objects that
   represent the type `T` or types assignable to `T`.

   `TypeForm(obj)` simply returns `obj` unchanged. This is useful for
   explicitly marking a value as a type form for static type checkers.

   Example:

```python
from typing import Any, TypeForm

def cast[T](typ: TypeForm[T], value: Any) -> T: ...

reveal_type(cast(int, "x"))  # Revealed type is "int"
```

   See `747` for details.

   New in version 3.15

**`TypeIs`**

   Special typing construct for marking user-defined type predicate functions.

   `TypeIs` can be used to annotate the return type of a user-defined
   type predicate function.  `TypeIs` only accepts a single type argument.
   At runtime, functions marked this way should return a boolean and take at
   least one positional argument.

   `TypeIs` aims to benefit *type narrowing* -- a technique used by static
   type checkers to determine a more precise type of an expression within a
   program's code flow.  Usually type narrowing is done by analyzing
   conditional code flow and applying the narrowing to a block of code.  The
   conditional expression here is sometimes referred to as a "type predicate":

```python
def is_str(val: str | float):
    # "isinstance" type predicate
    if isinstance(val, str):
        # Type of ``val`` is narrowed to ``str``
        ...
    else:
        # Else, type of ``val`` is narrowed to ``float``.
        ...
```

   Sometimes it would be convenient to use a user-defined boolean function
   as a type predicate.  Such a function should use `TypeIs[...]` or
   `TypeGuard` as its return type to alert static type checkers to
   this intention.  `TypeIs` usually has more intuitive behavior than
   `TypeGuard`, but it cannot be used when the input and output types
   are incompatible (e.g., `list[object]` to `list[int]`) or when the
   function does not return `True` for all instances of the narrowed type.

   Using  `-> TypeIs[NarrowedType]` tells the static type checker that for a given
   function:

   1. The return value is a boolean.
   2. If the return value is `True`, the type of its argument
      is the intersection of the argument's original type and `NarrowedType`.
   3. If the return value is `False`, the type of its argument
      is narrowed to exclude `NarrowedType`.

   For example:

```python
from typing import assert_type, final, TypeIs

class Parent: pass
class Child(Parent): pass
@final
class Unrelated: pass

def is_parent(val: object) -> TypeIs[Parent]:
    return isinstance(val, Parent)

def run(arg: Child | Unrelated):
    if is_parent(arg):
        # Type of ``arg`` is narrowed to the intersection
        # of ``Parent`` and ``Child``, which is equivalent to
        # ``Child``.
        assert_type(arg, Child)
    else:
        # Type of ``arg`` is narrowed to exclude ``Parent``,
        # so only ``Unrelated`` is left.
        assert_type(arg, Unrelated)
```

   The type inside `TypeIs` must be consistent with the type of the
   function's argument; if it is not, static type checkers will raise
   an error.  An incorrectly written `TypeIs` function can lead to
   unsound behavior in the type system; it is the user's responsibility
   to write such functions in a type-safe manner.

   If a `TypeIs` function is a class or instance method, then the type in
   `TypeIs` maps to the type of the second parameter (after `cls` or
   `self`).

   In short, the form `def foo(arg: TypeA) -> TypeIs[TypeB]: ...`,
   means that if `foo(arg)` returns `True`, then `arg` is an instance
   of `TypeB`, and if it returns `False`, it is not an instance of `TypeB`.

   `TypeIs` also works with type variables.  For more information, see
   `742` (Narrowing types with `TypeIs`).

   New in version 3.13

**`TypeGuard`**

   Special typing construct for marking user-defined type predicate functions.

   Type predicate functions are user-defined functions that return whether their
   argument is an instance of a particular type.
   `TypeGuard` works similarly to `TypeIs`, but has subtly different
   effects on type checking behavior (see below).

   Using  `-> TypeGuard` tells the static type checker that for a given
   function:

   1. The return value is a boolean.
   2. If the return value is `True`, the type of its argument
      is the type inside `TypeGuard`.

   `TypeGuard` also works with type variables.  See `647` for more details.

   For example:

```python
def is_str_list(val: list[object]) -> TypeGuard[list[str]]:
    '''Determines whether all objects in the list are strings'''
    return all(isinstance(x, str) for x in val)

def func1(val: list[object]):
    if is_str_list(val):
        # Type of ``val`` is narrowed to ``list[str]``.
        print(" ".join(val))
    else:
        # Type of ``val`` remains as ``list[object]``.
        print("Not a list of strings!")
```

   `TypeIs` and `TypeGuard` differ in the following ways:

   * `TypeIs` requires the narrowed type to be a subtype of the input type, while
     `TypeGuard` does not.  The main reason is to allow for things like
     narrowing `list[object]` to `list[str]` even though the latter
     is not a subtype of the former, since `list` is invariant.
   * When a `TypeGuard` function returns `True`, type checkers narrow the type of the
     variable to exactly the `TypeGuard` type. When a `TypeIs` function returns `True`,
     type checkers can infer a more precise type combining the previously known type of the
     variable with the `TypeIs` type. (Technically, this is known as an intersection type.)
   * When a `TypeGuard` function returns `False`, type checkers cannot narrow the type of
     the variable at all. When a `TypeIs` function returns `False`, type checkers can narrow
     the type of the variable to exclude the `TypeIs` type.

   New in version 3.10

**`Unpack`**

   Typing operator to conceptually mark an object as having been unpacked.

   For example, using the unpack operator `*` on a
   `type variable tuple` is equivalent to using `Unpack`
   to mark the type variable tuple as having been unpacked:

```python
Ts = TypeVarTuple('Ts')
tup: tuple[*Ts]
# Effectively does:
tup: tuple[Unpack[Ts]]
```

   In fact, `Unpack` can be used interchangeably with `*` in the context
   of `typing.TypeVarTuple` and
   `builtins.tuple` types. You might see `Unpack` being used
   explicitly in older versions of Python, where `*` couldn't be used in
   certain places:

```python
# In older versions of Python, TypeVarTuple and Unpack
# are located in the `typing_extensions` backports package.
from typing_extensions import TypeVarTuple, Unpack

Ts = TypeVarTuple('Ts')
tup: tuple[*Ts]         # Syntax error on Python <= 3.10!
tup: tuple[Unpack[Ts]]  # Semantically equivalent, and backwards-compatible
```

   `Unpack` can also be used along with `typing.TypedDict` for typing
   `**kwargs` in a function signature:

```python
from typing import TypedDict, Unpack

class Movie(TypedDict):
    name: str
    year: int

# This function expects two keyword arguments - `name` of type `str`
# and `year` of type `int`.
def foo(**kwargs: Unpack[Movie]): ...
```

   See `692` for more details on using `Unpack` for `**kwargs` typing.

   New in version 3.11

#### Building generic types and type aliases

The following classes should not be used directly as annotations.
Their intended purpose is to be building blocks
for creating generic types and type aliases.

These objects can be created through special syntax
(`type parameter lists` and the `type` statement).
For compatibility with Python 3.11 and earlier, they can also be created
without the dedicated syntax, as documented below.

**`Generic`**

   Abstract base class for generic types.

   A generic type is typically declared by adding a list of type parameters
   after the class name:

```python
class Mapping[KT, VT]:
    def __getitem__(self, key: KT) -> VT:
        ...
        # Etc.
```

   Such a class implicitly inherits from `Generic`.
   The runtime semantics of this syntax are discussed in the
   `Language Reference`.

   This class can then be used as follows:

```python
def lookup_name[X, Y](mapping: Mapping[X, Y], key: X, default: Y) -> Y:
    try:
        return mapping[key]
    except KeyError:
        return default
```

   Here the brackets after the function name indicate a
   `generic function`.

   For backwards compatibility, generic classes can also be
   declared by explicitly inheriting from
   `Generic`. In this case, the type parameters must be declared
   separately:

```python
KT = TypeVar('KT')
VT = TypeVar('VT')

class Mapping(Generic[KT, VT]):
    def __getitem__(self, key: KT) -> VT:
        ...
        # Etc.
```

**`TypeVar(name, *constraints, bound=None, covariant=False, contravariant=False, infer_variance=False, default=typing.NoDefault)`**

   Type variable.

   The preferred way to construct a type variable is via the dedicated syntax
   for `generic functions`,
   `generic classes`, and
   `generic type aliases`:

```python
class Sequence[T]:  # T is a TypeVar
    ...
```

   This syntax can also be used to create bounded and constrained type
   variables:

```python
class StrSequence[S: str]:  # S is a TypeVar with a `str` upper bound;
    ...                     # we can say that S is "bounded by `str`"

class StrOrBytesSequence[A: (str, bytes)]:  # A is a TypeVar constrained to str or bytes
    ...
```

   However, if desired, reusable type variables can also be constructed manually, like so:

```python
T = TypeVar('T')  # Can be anything
S = TypeVar('S', bound=str)  # Can be str or any subtype of str (including str itself)
A = TypeVar('A', str, bytes)  # Must be exactly str or bytes
```

   Type variables exist primarily for the benefit of static type
   checkers.  They serve as the parameters for generic types as well
   as for generic function and type alias definitions.
   See `Generic` for more
   information on generic types.  Generic functions work as follows:

```python
def repeat[T](x: T, n: int) -> Sequence[T]:
    """Return a list containing n references to x."""
    return [x]*n

def print_capitalized[S: str](x: S) -> S:
    """Print x capitalized, and return x."""
    print(x.capitalize())
    return x

def concatenate[A: (str, bytes)](x: A, y: A) -> A:
    """Add two strings or bytes objects together."""
    return x + y
```

   Note that type variables can be *bounded*, *constrained*, or neither, but
   cannot be both bounded *and* constrained.

   The variance of type variables is inferred by type checkers when they are created
   through the `type parameter syntax` or when
   `infer_variance=True` is passed.
   Manually created type variables may be explicitly marked covariant or contravariant by passing
   `covariant=True` or `contravariant=True`.
   By default, manually created type variables are invariant.
   See `484` and `695` for more details.

   Bounded type variables and constrained type variables have different
   semantics in several important ways. Using a *bounded* type variable means
   that the `TypeVar` will be solved using the most specific type possible:

```python
x = print_capitalized('a string')
reveal_type(x)  # revealed type is str

class StringSubclass(str):
    pass

y = print_capitalized(StringSubclass('another string'))
reveal_type(y)  # revealed type is StringSubclass

z = print_capitalized(45)  # error: int is not a subtype of str
```

   The upper bound of a type variable can be a concrete type, abstract type
   (ABC or Protocol), or even a union of types:

```python
# Can be anything with an __abs__ method
def print_abs[T: SupportsAbs](arg: T) -> None:
    print("Absolute value:", abs(arg))

U = TypeVar('U', bound=str|bytes)  # Can be any subtype of the union str|bytes
V = TypeVar('V', bound=SupportsAbs)  # Can be anything with an __abs__ method
```

   Using a *constrained* type variable, however, means that the `TypeVar`
   can only ever be solved as being exactly one of the constraints given:

```python
a = concatenate('one', 'two')
reveal_type(a)  # revealed type is str

b = concatenate(StringSubclass('one'), StringSubclass('two'))
reveal_type(b)  # revealed type is str, despite StringSubclass being passed in

c = concatenate('one', b'two')  # error: type variable 'A' can be either str or bytes in a function call, but not both
```

   At runtime, `isinstance(x, T)` will raise `TypeError`.

   **`__name__`**

      The name of the type variable.

   **`__covariant__`**

      Whether the type var has been explicitly marked as covariant.

   **`__contravariant__`**

      Whether the type var has been explicitly marked as contravariant.

   **`__infer_variance__`**

      Whether the type variable's variance should be inferred by type checkers.

      New in version 3.12

   **`__bound__`**

      The upper bound of the type variable, if any.

      Changed in version 3.12

         For type variables created through `type parameter syntax`,
         the bound is evaluated only when the attribute is accessed, not when
         the type variable is created (see `lazy-evaluation`).

   **`evaluate_bound`**

      An `evaluate function` corresponding to the `TypeVar.__bound__` attribute.
      When called directly, this method supports only the `annotationlib.Format.VALUE`
      format, which is equivalent to accessing the `TypeVar.__bound__` attribute directly,
      but the method object can be passed to `annotationlib.call_evaluate_function`
      to evaluate the value in a different format.

      New in version 3.14

   **`__constraints__`**

      A tuple containing the constraints of the type variable, if any.

      Changed in version 3.12

         For type variables created through `type parameter syntax`,
         the constraints are evaluated only when the attribute is accessed, not when
         the type variable is created (see `lazy-evaluation`).

   **`evaluate_constraints`**

      An `evaluate function` corresponding to the `TypeVar.__constraints__` attribute.
      When called directly, this method supports only the `annotationlib.Format.VALUE`
      format, which is equivalent to accessing the `TypeVar.__constraints__` attribute directly,
      but the method object can be passed to `annotationlib.call_evaluate_function`
      to evaluate the value in a different format.

      New in version 3.14

   **`__default__`**

      The default value of the type variable, or `typing.NoDefault` if it
      has no default.

      New in version 3.13

   **`evaluate_default`**

      An `evaluate function` corresponding to the `TypeVar.__default__` attribute.
      When called directly, this method supports only the `annotationlib.Format.VALUE`
      format, which is equivalent to accessing the `TypeVar.__default__` attribute directly,
      but the method object can be passed to `annotationlib.call_evaluate_function`
      to evaluate the value in a different format.

      New in version 3.14

   **`has_default()`**

      Return whether or not the type variable has a default value. This is equivalent
      to checking whether `__default__` is not the `typing.NoDefault`
      singleton, except that it does not force evaluation of the
      `lazily evaluated` default value.

      New in version 3.13

   Changed in version 3.12

      Type variables can now be declared using the
      `type parameter` syntax introduced by `695`.
      The `infer_variance` parameter was added.

   Changed in version 3.13

      Support for default values was added.

**`TypeVarTuple(name, *, bound=None, covariant=False, contravariant=False, infer_variance=False, default=typing.NoDefault)`**

   Type variable tuple. A specialized form of `type variable`
   that enables *variadic* generics.

   Type variable tuples can be declared in `type parameter lists`
   using a single asterisk (`*`) before the name:

```python
def move_first_element_to_last[T, *Ts](tup: tuple[T, *Ts]) -> tuple[*Ts, T]:
    return (*tup[1:], tup[0])
```

   Or by explicitly invoking the `TypeVarTuple` constructor:

```python
T = TypeVar("T")
Ts = TypeVarTuple("Ts")

def move_first_element_to_last(tup: tuple[T, *Ts]) -> tuple[*Ts, T]:
    return (*tup[1:], tup[0])
```

   A normal type variable enables parameterization with a single type. A type
   variable tuple, in contrast, allows parameterization with an
   *arbitrary* number of types by acting like an *arbitrary* number of type
   variables wrapped in a tuple. For example:

```python
# T is bound to int, Ts is bound to ()
# Return value is (1,), which has type tuple[int]
move_first_element_to_last(tup=(1,))

# T is bound to int, Ts is bound to (str,)
# Return value is ('spam', 1), which has type tuple[str, int]
move_first_element_to_last(tup=(1, 'spam'))

# T is bound to int, Ts is bound to (str, float)
# Return value is ('spam', 3.0, 1), which has type tuple[str, float, int]
move_first_element_to_last(tup=(1, 'spam', 3.0))

# This fails to type check (and fails at runtime)
# because tuple[()] is not compatible with tuple[T, *Ts]
# (at least one element is required)
move_first_element_to_last(tup=())
```

   Note the use of the unpacking operator `*` in `tuple[T, *Ts]`.
   Conceptually, you can think of `Ts` as a tuple of type variables
   `(T1, T2, ...)`. `tuple[T, *Ts]` would then become
   `tuple[T, *(T1, T2, ...)]`, which is equivalent to
   `tuple[T, T1, T2, ...]`. (Note that in older versions of Python, you might
   see this written using `Unpack` instead, as
   `Unpack[Ts]`.)

   Type variable tuples must *always* be unpacked. This helps distinguish type
   variable tuples from normal type variables:

```python
x: Ts          # Not valid
x: tuple[Ts]   # Not valid
x: tuple[*Ts]  # The correct way to do it
```

   Type variable tuples can be used in the same contexts as normal type
   variables. For example, in class definitions, arguments, and return types:

```python
class Array[*Shape]:
    def __getitem__(self, key: tuple[*Shape]) -> float: ...
    def __abs__(self) -> "Array[*Shape]": ...
    def get_shape(self) -> tuple[*Shape]: ...
```

   Type variable tuples can be happily combined with normal type variables:

```python
class Array[DType, *Shape]:  # This is fine
    pass

class Array2[*Shape, DType]:  # This would also be fine
    pass

class Height: ...
class Width: ...

float_array_1d: Array[float, Height] = Array()     # Totally fine
int_array_2d: Array[int, Height, Width] = Array()  # Yup, fine too
```

   However, note that at most one type variable tuple may appear in a single
   list of type arguments or type parameters:

```python
x: tuple[*Ts, *Ts]            # Not valid
class Array[*Shape, *Shape]:  # Not valid
    pass
```

   Finally, an unpacked type variable tuple can be used as the type annotation
   of `*args`:

```python
def call_soon[*Ts](
    callback: Callable[[*Ts], None],
    *args: *Ts
) -> None:
    ...
    callback(*args)
```

   In contrast to non-unpacked annotations of `*args` - e.g. `*args: int`,
   which would specify that *all* arguments are `int` - `*args: *Ts`
   enables reference to the types of the *individual* arguments in `*args`.
   Here, this allows us to ensure the types of the `*args` passed
   to `call_soon` match the types of the (positional) arguments of
   `callback`.

   See `646` for more details on type variable tuples.

   **`__name__`**

      The name of the type variable tuple.

   **`__covariant__`**

      Whether the type variable tuple has been explicitly marked as covariant.

      New in version 3.15

   **`__contravariant__`**

      Whether the type variable tuple has been explicitly marked as contravariant.

      New in version 3.15

   **`__infer_variance__`**

      Whether the type variable tuple's variance should be inferred by type checkers.

      New in version 3.15

   **`__default__`**

      The default value of the type variable tuple, or `typing.NoDefault` if it
      has no default.

      New in version 3.13

   **`evaluate_default`**

      An `evaluate function` corresponding to the `TypeVarTuple.__default__` attribute.
      When called directly, this method supports only the `annotationlib.Format.VALUE`
      format, which is equivalent to accessing the `TypeVarTuple.__default__` attribute directly,
      but the method object can be passed to `annotationlib.call_evaluate_function`
      to evaluate the value in a different format.

      New in version 3.14

   **`has_default()`**

      Return whether or not the type variable tuple has a default value. This is equivalent
      to checking whether `__default__` is not the `typing.NoDefault`
      singleton, except that it does not force evaluation of the
      `lazily evaluated` default value.

      New in version 3.13

   Type variable tuples created with `covariant=True` or
   `contravariant=True` can be used to declare covariant or contravariant
   generic types.  The `bound` argument is also accepted, similar to
   `TypeVar`, but its actual semantics are yet to be decided.

   New in version 3.11

   Changed in version 3.12

      Type variable tuples can now be declared using the
      `type parameter` syntax introduced by `695`.

   Changed in version 3.13

      Support for default values was added.

   Changed in version 3.15

      Added support for the `bound`, `covariant`, `contravariant`, and
      `infer_variance` parameters.

**`ParamSpec(name, *, bound=None, covariant=False, contravariant=False, infer_variance=False, default=typing.NoDefault)`**

   Parameter specification variable.  A specialized version of
   `type variables`.

   In `type parameter lists`, parameter specifications
   can be declared with two asterisks (`**`):

```python
type IntFunc[**P] = Callable[P, int]
```

   For compatibility with Python 3.11 and earlier, `ParamSpec` objects
   can also be created as follows:

```python
P = ParamSpec('P')
```

   Parameter specification variables exist primarily for the benefit of static
   type checkers.  They are used to forward the parameter types of one
   callable to another callable -- a pattern commonly found in higher order
   functions and decorators.  They are only valid when used in `Concatenate`,
   or as the first argument to `Callable`, or as parameters for user-defined
   Generics.  See `Generic` for more information on generic types.

   For example, to add basic logging to a function, one can create a decorator
   `add_logging` to log function calls.  The parameter specification variable
   tells the type checker that the callable passed into the decorator and the
   new callable returned by it have inter-dependent type parameters:

```python
from collections.abc import Callable
import logging

def add_logging[T, **P](f: Callable[P, T]) -> Callable[P, T]:
    '''A type-safe decorator to add logging to a function.'''
    def inner(*args: P.args, **kwargs: P.kwargs) -> T:
        logging.info(f'{f.__name__} was called')
        return f(*args, **kwargs)
    return inner

@add_logging
def add_two(x: float, y: float) -> float:
    '''Add two numbers together.'''
    return x + y
```

   Without `ParamSpec`, the simplest way to annotate this previously was to
   use a `TypeVar` with upper bound `Callable[..., Any]`.  However this
   causes two problems:

   1. The type checker can't type check the `inner` function because
      `*args` and `**kwargs` have to be typed `Any`.
   2. `cast` may be required in the body of the `add_logging`
      decorator when returning the `inner` function, or the static type
      checker must be told to ignore the `return inner`.

   **`args`**

   **`kwargs`**

      Since `ParamSpec` captures both positional and keyword parameters,
      `P.args` and `P.kwargs` can be used to split a `ParamSpec` into its
      components.  `P.args` represents the tuple of positional parameters in a
      given call and should only be used to annotate `*args`.  `P.kwargs`
      represents the mapping of keyword parameters to their values in a given call,
      and should be only be used to annotate `**kwargs`.  Both
      attributes require the annotated parameter to be in scope. At runtime,
      `P.args` and `P.kwargs` are instances respectively of
      `ParamSpecArgs` and `ParamSpecKwargs`.

   **`__name__`**

      The name of the parameter specification.

   **`__covariant__`**

      Whether the parameter specification has been explicitly marked as covariant.

   **`__contravariant__`**

      Whether the parameter specification has been explicitly marked as contravariant.

   **`__infer_variance__`**

      Whether the parameter specification's variance should be inferred by type checkers.

      New in version 3.12

   **`__default__`**

      The default value of the parameter specification, or `typing.NoDefault` if it
      has no default.

      New in version 3.13

   **`evaluate_default`**

      An `evaluate function` corresponding to the `ParamSpec.__default__` attribute.
      When called directly, this method supports only the `annotationlib.Format.VALUE`
      format, which is equivalent to accessing the `ParamSpec.__default__` attribute directly,
      but the method object can be passed to `annotationlib.call_evaluate_function`
      to evaluate the value in a different format.

      New in version 3.14

   **`has_default()`**

      Return whether or not the parameter specification has a default value. This is equivalent
      to checking whether `__default__` is not the `typing.NoDefault`
      singleton, except that it does not force evaluation of the
      `lazily evaluated` default value.

      New in version 3.13

   Parameter specification variables created with `covariant=True` or
   `contravariant=True` can be used to declare covariant or contravariant
   generic types.  The `bound` argument is also accepted, similar to
   `TypeVar`.  However the actual semantics of these keywords are yet to
   be decided.

   New in version 3.10

   Changed in version 3.12

      Parameter specifications can now be declared using the
      `type parameter` syntax introduced by `695`.

   Changed in version 3.13

      Support for default values was added.

   **Note:**
      Only parameter specification variables defined in global scope can
      be pickled.

   **See also:**
      * `612` -- Parameter Specification Variables (the PEP which introduced
        `ParamSpec` and `Concatenate`)
      * `Concatenate`
      * `annotating-callables`

**`ParamSpecArgs`**

           ParamSpecKwargs

   Arguments and keyword arguments attributes of a `ParamSpec`. The
   `P.args` attribute of a `ParamSpec` is an instance of `ParamSpecArgs`,
   and `P.kwargs` is an instance of `ParamSpecKwargs`. They are intended
   for runtime introspection and have no special meaning to static type checkers.

   Calling `get_origin` on either of these objects will return the
   original `ParamSpec`:

```python
>>> from typing import ParamSpec, get_origin
>>> P = ParamSpec("P")
>>> get_origin(P.args) is P
True
>>> get_origin(P.kwargs) is P
True
```

   New in version 3.10

**`TypeAliasType(name, value, *, type_params=(), qualname=None)`**

   The type of type aliases created through the `type` statement.

   Example:

```python
>>> type Alias = int
>>> type(Alias)
<class 'typing.TypeAliasType'>
```

   New in version 3.12

   **`__name__`**

      The name of the type alias:

```python
>>> type Alias = int
>>> Alias.__name__
'Alias'
```

   **`__qualname__`**

      The `qualified name` of the type alias:

```python
>>> class Class:
...     type Alias = int
...
>>> Class.Alias.__qualname__
'Class.Alias'
```

      New in version 3.15

   **`__module__`**

      The name of the module in which the type alias was defined:

```python
>>> type Alias = int
>>> Alias.__module__
'__main__'
```

      This attribute is writable.

      Changed in version 3.15

         The attribute is now writable.

   **`__type_params__`**

      The type parameters of the type alias, or an empty tuple if the alias is
      not generic:

```python
>>> type ListOrSet[T] = list[T] | set[T]
>>> ListOrSet.__type_params__
(T,)
>>> type NotGeneric = int
>>> NotGeneric.__type_params__
()
```

   **`__value__`**

      The type alias's value. This is `lazily evaluated`,
      so names used in the definition of the alias are not resolved until the
      `__value__` attribute is accessed:

```python
>>> type Mutually = Recursive
>>> type Recursive = Mutually
>>> Mutually
Mutually
>>> Recursive
Recursive
>>> Mutually.__value__
Recursive
>>> Recursive.__value__
Mutually
```

   **`evaluate_value`**

      An `evaluate function` corresponding to the `__value__` attribute.
      When called directly, this method supports only the `annotationlib.Format.VALUE`
      format, which is equivalent to accessing the `__value__` attribute directly,
      but the method object can be passed to `annotationlib.call_evaluate_function`
      to evaluate the value in a different format:

```python
>>> type Alias = undefined
>>> Alias.__value__
Traceback (most recent call last):
...
NameError: name 'undefined' is not defined
>>> from annotationlib import Format, call_evaluate_function
>>> Alias.evaluate_value(Format.VALUE)
Traceback (most recent call last):
...
NameError: name 'undefined' is not defined
>>> call_evaluate_function(Alias.evaluate_value, Format.FORWARDREF)
ForwardRef('undefined')
```

      New in version 3.14

   Type aliases support star unpacking using the `*Alias` syntax.
   This is equivalent to using `Unpack[Alias]` directly:

```python
>>> type Alias = tuple[int, str]
>>> type Unpacked = tuple[bool, *Alias]
>>> Unpacked.__value__
tuple[bool, typing.Unpack[Alias]]
```

   New in version 3.14

#### Other special directives

These functions and classes should not be used directly as annotations.
Their intended purpose is to be building blocks for creating and declaring
types.

**`NamedTuple`**

   Typed version of `collections.namedtuple`.

   Usage:

```python
class Employee(NamedTuple):
    name: str
    id: int
```

   This is equivalent to:

```python
Employee = collections.namedtuple('Employee', ['name', 'id'])
```

   To give a field a default value, you can assign to it in the class body:

```python
class Employee(NamedTuple):
    name: str
    id: int = 3

employee = Employee('Guido')
assert employee.id == 3
```

   Fields with a default value must come after any fields without a default.

   The types for each field name can be retrieved by calling
   `annotationlib.get_annotations` on the resulting class. (The field
   names are in the `_fields` attribute and the default values are in the
   `_field_defaults` attribute, both of which are part of the `collections.namedtuple`
   API.)

   `NamedTuple` subclasses can also have docstrings and methods:

```python
class Employee(NamedTuple):
    """Represents an employee."""
    name: str
    id: int = 3

    def __repr__(self) -> str:
        return f'<Employee {self.name}, id={self.id}>'
```

   `NamedTuple` subclasses can be generic:

```python
class Group[T](NamedTuple):
    key: T
    group: list[T]
```

   Backward-compatible usage:

```python
# For creating a generic NamedTuple on Python 3.11
T = TypeVar("T")

class Group(NamedTuple, Generic[T]):
    key: T
    group: list[T]

# A functional syntax is also supported
Employee = NamedTuple('Employee', [('name', str), ('id', int)])
```

   Changed in version 3.6
      Added support for `526` variable annotation syntax.

   Changed in version 3.6.1
      Added support for default values, methods, and docstrings.

   Changed in version 3.8
      The `_field_types` and `__annotations__` attributes are
      now regular dictionaries instead of instances of `OrderedDict`.

   Changed in version 3.9
      Removed the `_field_types` attribute in favor of the more
      standard `__annotations__` attribute which has the same information.

   Changed in version 3.9
      `NamedTuple` is now a function rather than a class.
      It can still be used as a class base, as described above.

   Changed in version 3.11
      Added support for generic namedtuples.

   Changed in version 3.14
      Using `super` (and the `__class__` `closure variable`) in methods of `NamedTuple` subclasses
      is unsupported and causes a `TypeError`.

**`NewType(name, tp)`**

   Helper class to create low-overhead `distinct types`.

   A `NewType` is considered a distinct type by a type checker. At runtime,
   however, calling a `NewType` returns its argument unchanged.

   Usage:

```python
UserId = NewType('UserId', int)  # Declare the NewType "UserId"
first_user = UserId(1)  # "UserId" returns the argument unchanged at runtime
```

   **`__module__`**

      The name of the module in which the new type is defined.

   **`__name__`**

      The name of the new type.

   **`__supertype__`**

      The type that the new type is based on.

   New in version 3.5.2

   Changed in version 3.10
      `NewType` is now a class rather than a function.

**`Protocol(Generic)`**

   Base class for protocol classes.

   Protocol classes are defined like this:

```python
class Proto(Protocol):
    def meth(self) -> int:
        ...
```

   Such classes are primarily used with static type checkers that recognize
   structural subtyping (static duck-typing), for example:

```python
class C:
    def meth(self) -> int:
        return 0

def func(x: Proto) -> int:
    return x.meth()

func(C())  # Passes static type check
```

   See `544` for more details. Protocol classes decorated with
   `runtime_checkable` (described later) act as simple-minded runtime
   protocols that check only the presence of given attributes, ignoring their
   type signatures. Protocol classes without this decorator cannot be used
   as the second argument to `isinstance` or `issubclass`.

   Protocol classes can be generic, for example:

```python
class GenProto[T](Protocol):
    def meth(self) -> T:
        ...
```

   In code that needs to be compatible with Python 3.11 or older, generic
   Protocols can be written as follows:

```python
T = TypeVar("T")

class GenProto(Protocol[T]):
    def meth(self) -> T:
        ...
```

   New in version 3.8

      It is deprecated to call `isinstance` and `issubclass` checks on
      protocol classes that were not explicitly decorated with `runtime_checkable`
      but that inherit from a runtime-checkable protocol class. This will throw
      a `TypeError` in Python 3.20.

**`runtime_checkable`**

   Mark a protocol class as a runtime protocol.

   Such a protocol can be used with `isinstance` and `issubclass`.
   This allows a simple-minded structural check, very similar to "one-trick ponies"
   in `collections.abc` such as `collections.abc.Iterable`.  For example:

```python
@runtime_checkable
class Closable(Protocol):
    def close(self): ...

assert isinstance(open('/some/file'), Closable)

@runtime_checkable
class Named(Protocol):
    name: str

import threading
assert isinstance(threading.Thread(name='Bob'), Named)
```

   Runtime checkability of protocols is not inherited. A subclass of a runtime-checkable protocol
   is only runtime-checkable if it is explicitly marked as such, regardless of class hierarchy:

```python
@runtime_checkable
class Iterable(Protocol):
    def __iter__(self): ...

# Without @runtime_checkable, Reversible would no longer be runtime-checkable.
@runtime_checkable
class Reversible(Iterable, Protocol):
    def __reversed__(self): ...
```

   This decorator raises `TypeError` when applied to a non-protocol class.

   **Note:**

        `runtime_checkable` will check only the presence of the required
        methods or attributes, not their type signatures or types.
        For example, `ssl.SSLObject`
        is a class, therefore it passes an `issubclass`
        check against `Callable`. However, the
        `ssl.SSLObject.__init__` method exists only to raise a
        `TypeError` with a more informative message, therefore making
        it impossible to call (instantiate) `ssl.SSLObject`.

   **Note:**

        An `isinstance` check against a runtime-checkable protocol can be
        surprisingly slow compared to an `isinstance()` check against
        a non-protocol class. Consider using alternative idioms such as
        `hasattr` calls for structural checks in performance-sensitive
        code.

   New in version 3.8

   Changed in version 3.12
      The internal implementation of `isinstance` checks against
      runtime-checkable protocols now uses `inspect.getattr_static`
      to look up attributes (previously, `hasattr` was used).
      As a result, some objects which used to be considered instances
      of a runtime-checkable protocol may no longer be considered instances
      of that protocol on Python 3.12+, and vice versa.
      Most users are unlikely to be affected by this change.

   Changed in version 3.12
      The members of a runtime-checkable protocol are now considered "frozen"
      at runtime as soon as the class has been created. Monkey-patching
      attributes onto a runtime-checkable protocol will still work, but will
      have no impact on `isinstance` checks comparing objects to the
      protocol. See `What's new in Python 3.12`
      for more details.

      It is deprecated to call `isinstance` and `issubclass` checks on
      protocol classes that were not explicitly decorated with `runtime_checkable`
      but that inherit from a runtime-checkable protocol class. This will throw
      a `TypeError` in Python 3.20.

**`TypedDict(dict)`**

   Special construct to add type hints to a dictionary.
   At runtime "`TypedDict` instances" are simply `dicts`.

   `TypedDict` declares a dictionary type that expects all of its
   instances to have a certain set of keys, where each key is
   associated with a value of a consistent type. This expectation
   is not checked at runtime but is only enforced by type checkers.
   Usage:

```python
class Point2D(TypedDict):
    x: int
    y: int
    label: str

a: Point2D = {'x': 1, 'y': 2, 'label': 'good'}  # OK
b: Point2D = {'z': 3, 'label': 'bad'}           # Fails type check

assert Point2D(x=1, y=2, label='first') == dict(x=1, y=2, label='first')
```

   An alternative way to create a `TypedDict` is by using
   function-call syntax. The second argument must be a literal `dict`:

```python
Point2D = TypedDict('Point2D', {'x': int, 'y': int, 'label': str})
```

   This functional syntax allows defining keys which are not valid
   `identifiers`, for example because they are
   keywords or contain hyphens, or when key names must not be
   `mangled` like regular private names:

```python
# raises SyntaxError
class Point2D(TypedDict):
    in: int  # 'in' is a keyword
    x-y: int  # name with hyphens

class Definition(TypedDict):
    __schema: str  # mangled to `_Definition__schema`

# OK, functional syntax
Point2D = TypedDict('Point2D', {'in': int, 'x-y': int})
Definition = TypedDict('Definition', {'__schema': str})  # not mangled
```

   By default, all keys must be present in a `TypedDict`. It is possible to
   mark individual keys as non-required using `NotRequired`:

```python
class Point2D(TypedDict):
    x: int
    y: int
    label: NotRequired[str]

# Alternative syntax
Point2D = TypedDict('Point2D', {'x': int, 'y': int, 'label': NotRequired[str]})
```

   This means that a `Point2D` `TypedDict` can have the `label`
   key omitted.

   It is also possible to mark all keys as non-required by default
   by specifying a totality of `False`:

```python
class Point2D(TypedDict, total=False):
    x: int
    y: int

# Alternative syntax
Point2D = TypedDict('Point2D', {'x': int, 'y': int}, total=False)
```

   This means that a `Point2D` `TypedDict` can have any of the keys
   omitted. A type checker is only expected to support a literal `False` or
   `True` as the value of the `total` argument. `True` is the default
   and makes items defined in the class body required unless marked with
   `NotRequired`.

   Individual keys of a `total=False` `TypedDict` can be marked as
   required using `Required`:

```python
class Point2D(TypedDict, total=False):
    x: Required[int]
    y: Required[int]
    label: str

# Alternative syntax
Point2D = TypedDict('Point2D', {
    'x': Required[int],
    'y': Required[int],
    'label': str
}, total=False)
```

   It is possible for a `TypedDict` type to inherit from one or more other `TypedDict` types
   using the class-based syntax.
   Usage:

```python
class Point3D(Point2D):
    z: int
```

   `Point3D` has three items: `x`, `y` and `z`. It is equivalent to this
   definition:

```python
class Point3D(TypedDict):
    x: int
    y: int
    z: int
```

   By default, a `TypedDict` is open, meaning that it may contain additional keys
   at runtime beyond those defined in the class body. The *closed* class argument can
   be used to control this; if `closed=True`, the `TypedDict` cannot contain additional keys.

```python
class ClosedPoint(TypedDict, closed=True):
    x: int
    y: int

class ClosedPoint3D(ClosedPoint):  # type checker error: cannot add keys to a closed TypedDict
    z: int
```

   Setting `closed=False` explicitly requests the default open behavior. If the argument is not
   passed, this state is inherited from the parent class.

   In addition to being open or closed, a `TypedDict` can also be configured to have extra items.
   If the *extra_items* class argument is set to a type, the `TypedDict` can contain arbitrary
   additional keys, but the values of those keys must be of the specified type.

```python
class ExtraItemsPoint(TypedDict, extra_items=int):
    x: int
    y: int

point: ExtraItemsPoint = {'x': 1, 'y': 2, 'anything': 3}  # OK
```

   The *extra_items* argument is also inherited through subclassing. It is unset
   by default, and it may not be used together with the *closed* argument.

   A `TypedDict` cannot inherit from a non-\ `TypedDict` class,
   except for `Generic`. For example:

```python
class X(TypedDict):
    x: int

class Y(TypedDict):
    y: int

class Z(object): pass  # A non-TypedDict class

class XY(X, Y): pass  # OK

class XZ(X, Z): pass  # raises TypeError
```

   A `TypedDict` can be generic:

```python
class Group[T](TypedDict):
    key: T
    group: list[T]
```

   To create a generic `TypedDict` that is compatible with Python 3.11
   or lower, inherit from `Generic` explicitly:

```python
T = TypeVar("T")

class Group(TypedDict, Generic[T]):
    key: T
    group: list[T]
```

   A `TypedDict` can be introspected via `annotationlib.get_annotations`
   (see `annotations-howto` for more information on annotations best practices)
   and the following attributes:

   **`__total__`**

      This attribute gives the value of the `total` class argument.

```python
>>> from typing import NotRequired, TypedDict
>>> class LabeledPoint(TypedDict, total=True):
...     x: int
...     y: int
...     label: NotRequired[str]
...
>>> LabeledPoint.__total__
True
>>> LabeledPoint.__optional_keys__
frozenset({'label'})
>>> class Point2D(TypedDict, total=False): pass
>>> Point2D.__total__
False
>>> class Point3D(Point2D): pass
>>> Point3D.__total__
True
```

      This attribute reflects *only* the value of the `total` argument
      to the current `TypedDict` class, not whether the class is semantically
      total. For example, a `TypedDict` with `__total__` set to `True` may
      have keys marked with `NotRequired`, or it may inherit from another
      `TypedDict` with `total=False`. Therefore, it is generally better to use
      `__required_keys__` and `__optional_keys__` for introspection.

   **`__required_keys__`**

      New in version 3.9

   **`__optional_keys__`**

      `Point2D.__required_keys__` and `Point2D.__optional_keys__` return
      `frozenset` objects containing required and non-required keys, respectively.

      Keys marked with `Required` will always appear in `__required_keys__`
      and keys marked with `NotRequired` will always appear in `__optional_keys__`.

      For backwards compatibility with Python 3.10 and below,
      it is also possible to use inheritance to declare both required and
      non-required keys in the same `TypedDict`. This is done by declaring a
      `TypedDict` with one value for the `total` argument and then
      inheriting from it in another `TypedDict` with a different value for
      `total`:

```python
>>> class Point2D(TypedDict, total=False):
...     x: int
...     y: int
...
>>> class Point3D(Point2D):
...     z: int
...
>>> Point3D.__required_keys__ == frozenset({'z'})
True
>>> Point3D.__optional_keys__ == frozenset({'x', 'y'})
True
```

      New in version 3.9

      **Note:**

         If `from __future__ import annotations` is used or if annotations
         are given as strings, annotations are not evaluated when the
         `TypedDict` is defined. Therefore, the runtime introspection that
         `__required_keys__` and `__optional_keys__` rely on may not work
         properly, and the values of the attributes may be incorrect.

   **`__readonly_keys__`**

      A `frozenset` containing the names of all read-only keys. Keys
      are read-only if they carry the `ReadOnly` qualifier.

      New in version 3.13

   **`__mutable_keys__`**

      A `frozenset` containing the names of all mutable keys. Keys
      are mutable if they do not carry the `ReadOnly` qualifier.

      New in version 3.13

   **`__closed__`**

      The value of the *closed* class argument. It can be `True`, `False`, or `None`.

   **`__extra_items__`**

      The value of the *extra_items* class argument. It can be a valid type or `NoExtraItems`.

   See the [TypedDict](https://typing.python.org/en/latest/spec/typeddict.html#typeddict) section in the typing documentation for more examples and detailed rules.

   New in version 3.8

   Changed in version 3.9
      `TypedDict` is now a function rather than a class.
      It can still be used as a class base, as described above.

   Changed in version 3.11
      Added support for marking individual keys as `Required` or `NotRequired`.
      See `655`.

   Changed in version 3.11
      Added support for generic `TypedDict`\ s.

   Changed in version 3.13
      Removed support for the keyword-argument method of creating `TypedDict`\ s.

   Changed in version 3.13
      Support for the `ReadOnly` qualifier was added. See `705`.

   Changed in version 3.15
      Support for the *closed* and *extra_items* class arguments was added. See `728`.

### Protocols

The following protocols are provided by the `typing` module. All are decorated
with `runtime_checkable`.

**`SupportsAbs`**

    A protocol with one abstract method `__abs__` that is covariant
    in its return type.

**`SupportsBytes`**

    A protocol with one abstract method `__bytes__`.

**`SupportsComplex`**

    A protocol with one abstract method `__complex__`.

**`SupportsFloat`**

    A protocol with one abstract method `__float__`.

**`SupportsIndex`**

    A protocol with one abstract method `__index__`.

    New in version 3.8

**`SupportsInt`**

    A protocol with one abstract method `__int__`.

**`SupportsRound`**

    A protocol with one abstract method `__round__`
    that is covariant in its return type.

### ABCs and Protocols for working with I/O

**`IO[AnyStr]`**

           TextIO
           BinaryIO

   Generic class `IO[AnyStr]` and its subclasses `TextIO(IO[str])`
   and `BinaryIO(IO[bytes])`
   represent the types of I/O streams such as returned by
   `open`. Please note that these classes are not protocols, and
   their interface is fairly broad.

The protocols `io.Reader` and `io.Writer` offer a simpler
alternative for argument types, when only the `read()` or `write()`
methods are accessed, respectively:

```python
def read_and_write(reader: Reader[str], writer: Writer[bytes]):
    data = reader.read()
    writer.write(data.encode())
```

Also consider using `collections.abc.Iterable` for iterating over
the lines of an input stream:

```python
def read_config(stream: Iterable[str]):
    for line in stream:
        ...
```

### Functions and decorators

**`cast(typ, val)`**

   Cast a value to a type.

   This returns the value unchanged.  To the type checker this
   signals that the return value has the designated type, but at
   runtime we intentionally don't check anything (we want this
   to be as fast as possible).

**`assert_type(val, typ, /)`**

   Ask a static type checker to confirm that *val* has an inferred type of *typ*.

   At runtime this does nothing: it returns the first argument unchanged with no
   checks or side effects, no matter the actual type of the argument.

   When a static type checker encounters a call to `assert_type()`, it
   emits an error if the value is not of the specified type:

```python
def greet(name: str) -> None:
    assert_type(name, str)  # OK, inferred type of `name` is `str`
    assert_type(name, int)  # type checker error
```

   This function is useful for ensuring the type checker's understanding of a
   script is in line with the developer's intentions:

```python
def complex_function(arg: object):
    # Do some complex type-narrowing logic,
    # after which we hope the inferred type will be `int`
    ...
    # Test whether the type checker correctly understands our function
    assert_type(arg, int)
```

   New in version 3.11

**`assert_never(arg, /)`**

   Ask a static type checker to confirm that a line of code is unreachable.

   Example:

```python
def int_or_str(arg: int | str) -> None:
    match arg:
        case int():
            print("It's an int")
        case str():
            print("It's a str")
        case _ as unreachable:
            assert_never(unreachable)
```

   Here, the annotations allow the type checker to infer that the
   last case can never execute, because `arg` is either
   an `int` or a `str`, and both options are covered by
   earlier cases.

   If a type checker finds that a call to `assert_never()` is
   reachable, it will emit an error. For example, if the type annotation
   for `arg` was instead `int | str | float`, the type checker would
   emit an error pointing out that `unreachable` is of type `float`.
   For a call to `assert_never` to pass type checking, the inferred type of
   the argument passed in must be the bottom type, `Never`, and nothing
   else.

   At runtime, this throws an exception when called.

   **See also:**
      [Unreachable Code and Exhaustiveness Checking](https://typing.python.org/en/latest/guides/unreachable.html) has more
      information about exhaustiveness checking with static typing.

   New in version 3.11

**`reveal_type(obj, /)`**

   Ask a static type checker to reveal the inferred type of an expression.

   When a static type checker encounters a call to this function,
   it emits a diagnostic with the inferred type of the argument. For example:

```python
x: int = 1
reveal_type(x)  # Revealed type is "builtins.int"
```

   This can be useful when you want to debug how your type checker
   handles a particular piece of code.

   At runtime, this function prints the runtime type of its argument to
   `sys.stderr` and returns the argument unchanged (allowing the call to
   be used within an expression):

```python
x = reveal_type(1)  # prints "Runtime type is int"
print(x)  # prints "1"
```

   Note that the runtime type may be different from (more or less specific
   than) the type statically inferred by a type checker.

   Most type checkers support `reveal_type()` anywhere, even if the
   name is not imported from `typing`. Importing the name from
   `typing`, however, allows your code to run without runtime errors and
   communicates intent more clearly.

   New in version 3.11

**`dataclass_transform(*, eq_default=True, order_default=False, \`**

                                   kw_only_default=False, frozen_default=False, \
                                   field_specifiers=(), **kwargs)

   Decorator to mark an object as providing
   `dataclass`-like behavior.

   `@dataclass_transform` may be used to
   decorate a class, metaclass, or a function that is itself a decorator.
   The presence of `@dataclass_transform()` tells a static type checker that the
   decorated object performs runtime "magic" that
   transforms a class in a similar way to
   `dataclasses.dataclass`.

   Example usage with a decorator function:

```python
@dataclass_transform()
def create_model[T](cls: type[T]) -> type[T]:
    ...
    return cls

@create_model
class CustomerModel:
    id: int
    name: str
```

   On a base class:

```python
@dataclass_transform()
class ModelBase: ...

class CustomerModel(ModelBase):
    id: int
    name: str
```

   On a metaclass:

```python
@dataclass_transform()
class ModelMeta(type): ...

class ModelBase(metaclass=ModelMeta): ...

class CustomerModel(ModelBase):
    id: int
    name: str
```

   The `CustomerModel` classes defined above will
   be treated by type checkers similarly to classes created with
   `dataclasses.dataclass`.
   For example, type checkers will assume these classes have
   `__init__` methods that accept `id` and `name`.

   The decorated class, metaclass, or function may accept the following bool
   arguments which type checkers will assume have the same effect as they
   would have on the
   `dataclasses.dataclass` decorator: `init`,
   `eq`, `order`, `unsafe_hash`, `frozen`, `match_args`,
   `kw_only`, and `slots`. It must be possible for the value of these
   arguments (`True` or `False`) to be statically evaluated.

   The arguments to the `@dataclass_transform` decorator can be used to
   customize the default behaviors of the decorated class, metaclass, or
   function:

   :param bool eq_default:
       Indicates whether the `eq` parameter is assumed to be
       `True` or `False` if it is omitted by the caller.
       Defaults to `True`.

   :param bool order_default:
       Indicates whether the `order` parameter is
       assumed to be `True` or `False` if it is omitted by the caller.
       Defaults to `False`.

   :param bool kw_only_default:
       Indicates whether the `kw_only` parameter is
       assumed to be `True` or `False` if it is omitted by the caller.
       Defaults to `False`.

   :param bool frozen_default:
       Indicates whether the `frozen` parameter is
       assumed to be `True` or `False` if it is omitted by the caller.
       Defaults to `False`.

       New in version 3.12

   :param field_specifiers:
       Specifies a static list of supported classes
       or functions that describe fields, similar to `dataclasses.field`.
       Defaults to `()`.
   :type field_specifiers: tuple[Callable[..., Any], ...]

   :param Any \**kwargs:
       Arbitrary other keyword arguments are accepted in order to allow for
       possible future extensions.

   Type checkers recognize the following optional parameters on field
   specifiers:

      * - Parameter name
        - Description
      * - `init`
        - Indicates whether the field should be included in the
          synthesized `__init__` method. If unspecified, `init` defaults to
          `True`.
      * - `default`
        - Provides the default value for the field.
      * - `default_factory`
        - Provides a runtime callback that returns the
          default value for the field. If neither `default` nor
          `default_factory` are specified, the field is assumed to have no
          default value and must be provided a value when the class is
          instantiated.
      * - `factory`
        - An alias for the `default_factory` parameter on field specifiers.
      * - `kw_only`
        - Indicates whether the field should be marked as
          keyword-only. If `True`, the field will be keyword-only. If
          `False`, it will not be keyword-only. If unspecified, the value of
          the `kw_only` parameter on the object decorated with
          `@dataclass_transform` will be used, or if that is unspecified, the
          value of `kw_only_default` on `@dataclass_transform` will be used.
      * - `alias`
        - Provides an alternative name for the field. This alternative
          name is used in the synthesized `__init__` method.

   At runtime, this decorator records its arguments in the
   `__dataclass_transform__` attribute on the decorated object.
   It has no other runtime effect.

   See `681` for more details.

   New in version 3.11

**`overload`**

   Decorator for creating overloaded functions and methods.

   The `@overload` decorator allows describing functions and methods
   that support multiple different combinations of argument types. A series
   of `@overload`-decorated definitions must be followed by exactly one
   non-`@overload`-decorated definition (for the same function/method).

   `@overload`-decorated definitions are for the benefit of the
   type checker only, since they will be overwritten by the
   non-`@overload`-decorated definition. The non-`@overload`-decorated
   definition, meanwhile, will be used at
   runtime but should be ignored by a type checker.  At runtime, calling
   an `@overload`-decorated function directly will raise
   `NotImplementedError`.

   An example of overload that gives a more
   precise type than can be expressed using a union or a type variable:

```python
@overload
def process(response: None) -> None:
    ...
@overload
def process(response: int) -> tuple[int, str]:
    ...
@overload
def process(response: bytes) -> str:
    ...
def process(response):
    ...  # actual implementation goes here
```

   See `484` for more details and comparison with other typing semantics.

   Changed in version 3.11
      Overloaded functions can now be introspected at runtime using
      `get_overloads`.

**`get_overloads(func)`**

   Return a sequence of `overload`-decorated definitions for
   *func*.

   *func* is the function object for the implementation of the
   overloaded function. For example, given the definition of `process` in
   the documentation for `overload`,
   `get_overloads(process)` will return a sequence of three function objects
   for the three defined overloads. If called on a function with no overloads,
   `get_overloads()` returns an empty sequence.

   `get_overloads()` can be used for introspecting an overloaded function at
   runtime.

   New in version 3.11

**`clear_overloads()`**

   Clear all registered overloads in the internal registry.

   This can be used to reclaim the memory used by the registry.

   New in version 3.11

**`final`**

   Decorator to indicate final methods and final classes.

   Decorating a method with `@final` indicates to a type checker that the
   method cannot be overridden in a subclass. Decorating a class with `@final`
   indicates that it cannot be subclassed.

   For example:

```python
class Base:
    @final
    def done(self) -> None:
        ...
class Sub(Base):
    def done(self) -> None:  # Error reported by type checker
        ...

@final
class Leaf:
    ...
class Other(Leaf):  # Error reported by type checker
    ...
```

   There is no runtime checking of these properties. See `591` for
   more details.

   New in version 3.8

   Changed in version 3.11
      The decorator will now attempt to set a `__final__` attribute to `True`
      on the decorated object. Thus, a check like
      `if getattr(obj, "__final__", False)` can be used at runtime
      to determine whether an object `obj` has been marked as final.
      If the decorated object does not support setting attributes,
      the decorator returns the object unchanged without raising an exception.

**`no_type_check`**

   Decorator to indicate that annotations are not type hints.

   This works as a class or function `decorator`.  With a class, it
   applies recursively to all methods and classes defined in that class
   (but not to methods defined in its superclasses or subclasses). Type
   checkers will ignore all annotations in a function or class with this
   decorator.

   `@no_type_check` mutates the decorated object in place.

**`override`**

   Decorator to indicate that a method in a subclass is intended to override a
   method or attribute in a superclass.

   Type checkers should emit an error if a method decorated with `@override`
   does not, in fact, override anything.
   This helps prevent bugs that may occur when a base class is changed without
   an equivalent change to a child class.

   For example:

```python
class Base:
    def log_status(self) -> None:
        ...

class Sub(Base):
    @override
    def log_status(self) -> None:  # Okay: overrides Base.log_status
        ...

    @override
    def done(self) -> None:  # Error reported by type checker
        ...
```

   There is no runtime checking of this property.

   The decorator will attempt to set an `__override__` attribute to `True` on
   the decorated object. Thus, a check like
   `if getattr(obj, "__override__", False)` can be used at runtime to determine
   whether an object `obj` has been marked as an override.  If the decorated object
   does not support setting attributes, the decorator returns the object unchanged
   without raising an exception.

   See `698` for more details.

   New in version 3.12

**`disjoint_base`**

   Decorator to mark a class as a disjoint base.

   Type checkers do not allow child classes of a disjoint base `C` to
   inherit from other disjoint bases that are not parent or child classes of `C`.

   For example:

```python
@disjoint_base
class Disjoint1: pass

@disjoint_base
class Disjoint2: pass

class Disjoint3(Disjoint1, Disjoint2): pass  # Type checker error
```

   Type checkers can use knowledge of disjoint bases to detect unreachable code
   and determine when two types can overlap.

   The corresponding runtime concept is a solid base (see `multiple-inheritance`).
   Classes that are solid bases at runtime can be marked with `@disjoint_base` in stub files.
   Users may also mark other classes as disjoint bases to indicate to type checkers that
   multiple inheritance with other disjoint bases should not be allowed.

   Note that the concept of a solid base is a CPython implementation
   detail, and the exact set of standard library classes that are
   disjoint bases at runtime may change in future versions of Python.

   New in version 3.15

**`type_check_only`**

   Decorator to mark a class or function as unavailable at runtime.

   This decorator is itself not available at runtime. It is mainly
   intended to mark classes that are defined in type stub files if
   an implementation returns an instance of a private class:

```python
@type_check_only
class Response:  # private or not available at runtime
    code: int
    def get_header(self, name: str) -> str: ...

def fetch_response() -> Response: ...
```

   Note that returning instances of private classes is not recommended.
   It is usually preferable to make such classes public.

### Introspection helpers

**`get_type_hints(obj, globalns=None, localns=None, include_extras=False, *, format=Format.VALUE)`**

   Return a dictionary containing type hints for a function, method, module,
   class object, or other callable object.

   This is often the same as `annotationlib.get_annotations`, but this
   function makes the following changes to the annotations dictionary:

   * Forward references encoded as string literals or `ForwardRef`
     objects are handled by evaluating them in *globalns*, *localns*, and
     (where applicable) *obj*'s `type parameter` namespace.
     If *globalns* or *localns* is not given, appropriate namespace
     dictionaries are inferred from *obj*.
   * `None` is replaced with `types.NoneType`.
   * If `no_type_check` has been applied to *obj*, an
     empty dictionary is returned.
   * If *obj* is a class `C`, the function returns a dictionary that merges
     annotations from `C`'s base classes with those on `C` directly. This
     is done by traversing `C.__mro__` and iteratively
     combining
     `annotations` of each base class. Annotations
     on classes appearing earlier in the `method resolution order` always
     take precedence over annotations on classes appearing later in the method
     resolution order.
   * The function recursively replaces all occurrences of
     `Annotated[T, ...]`, `Required[T]`, `NotRequired[T]`, and `ReadOnly[T]`
     with `T`, unless *include_extras* is set to `True` (see
     `Annotated` for more information).

   **Caution:**

      This function may execute arbitrary code contained in annotations.
      See `annotationlib-security` for more information.

   **Note:**

      If `Format.VALUE` is used and any
      forward references in the annotations of *obj* are not resolvable, a
      `NameError` exception is raised. For example, this can happen
      with names imported under `if TYPE_CHECKING`.
      More generally, any kind of exception can be raised if an annotation
      contains invalid Python code.

   **Note:**

      Calling `get_type_hints` on an instance is not supported.
      To retrieve annotations for an instance, call
      `get_type_hints` on the instance's class instead
      (for example, `get_type_hints(type(obj))`).

   Changed in version 3.9
      Added `include_extras` parameter as part of `593`.
      See the documentation on `Annotated` for more information.

   Changed in version 3.11
      Previously, `Optional[t]` was added for function and method annotations
      if a default value equal to `None` was set.
      Now the annotation is returned unchanged.

   Changed in version 3.14
      Added the `format` parameter. See the documentation on
      `annotationlib.get_annotations` for more information.

   Changed in version 3.14
      Calling `get_type_hints` on instances is no longer supported.
      Some instances were accepted in earlier versions as an undocumented
      implementation detail.

**`get_origin(tp)`**

   Get the unsubscripted version of a type: for a typing object of the form
   `X[Y, Z, ...]` return `X`.

   If `X` is a typing-module alias for a builtin or
   `collections` class, it will be normalized to the original class.
   If `X` is an instance of `ParamSpecArgs` or `ParamSpecKwargs`,
   return the underlying `ParamSpec`.
   Return `None` for unsupported objects.

   Examples:

```python
assert get_origin(str) is None
assert get_origin(Dict[str, int]) is dict
assert get_origin(Union[int, str]) is Union
assert get_origin(Annotated[str, "metadata"]) is Annotated
P = ParamSpec('P')
assert get_origin(P.args) is P
assert get_origin(P.kwargs) is P
```

   New in version 3.8

**`get_args(tp)`**

   Get type arguments with all substitutions performed: for a typing object
   of the form `X[Y, Z, ...]` return `(Y, Z, ...)`.

   If `X` is a union or `Literal` contained in another
   generic type, the order of `(Y, Z, ...)` may be different from the order
   of the original arguments `[Y, Z, ...]` due to type caching.
   Return `()` for unsupported objects.

   Examples:

```python
assert get_args(int) == ()
assert get_args(Dict[int, str]) == (int, str)
assert get_args(Union[int, str]) == (int, str)
```

   New in version 3.8

**`get_protocol_members(tp)`**

   Return the set of members defined in a `Protocol`.

```python
>>> from typing import Protocol, get_protocol_members
>>> class P(Protocol):
...     def a(self) -> str: ...
...     b: int
>>> get_protocol_members(P) == frozenset({'a', 'b'})
True
```

   Raise `TypeError` for arguments that are not Protocols.

   New in version 3.13

**`is_protocol(tp)`**

   Determine if a type is a `Protocol`.

   For example:

```python
class P(Protocol):
    def a(self) -> str: ...
    b: int

assert is_protocol(P)
assert not is_protocol(int)
```

   This function only returns true for `Protocol` classes, not for
   `generic aliases` of them:

```python
class GenericP[T](Protocol):
    def a(self) -> T: ...
    b: int

assert not is_protocol(GenericP[int])
```

   New in version 3.13

**`is_typeddict(tp)`**

   Check if a type is a `TypedDict`.

   For example:

```python
class Film(TypedDict):
    title: str
    year: int

assert is_typeddict(Film)
assert not is_typeddict(list | str)

# TypedDict is a factory for creating typed dicts,
# not a typed dict itself
assert not is_typeddict(TypedDict)
```

   This function only returns true for `TypedDict` classes, not for
   `generic aliases` of them:

```python
class GenericFilm[T](TypedDict):
    title: str
    year: T

assert not is_typeddict(GenericFilm[int])
```

   New in version 3.10

**`ForwardRef`**

   Class used for internal typing representation of string forward references.

   For example, `List["SomeClass"]` is implicitly transformed into
   `List[ForwardRef("SomeClass")]`.  `ForwardRef` should not be instantiated by
   a user, but may be used by introspection tools.

   **Note:**
      `585` generic types such as `list["SomeClass"]` will not be
      implicitly transformed into `list[ForwardRef("SomeClass")]` and thus
      will not automatically resolve to `list[SomeClass]`.

   New in version 3.7.4

   Changed in version 3.14
      This is now an alias for `annotationlib.ForwardRef`. Several undocumented
      behaviors of this class have been changed; for example, after a `ForwardRef` has
      been evaluated, the evaluated value is no longer cached.

**`evaluate_forward_ref(forward_ref, *, owner=None, globals=None, locals=None, type_params=None, format=annotationlib.Format.VALUE)`**

   Evaluate an `annotationlib.ForwardRef` as a `type hint`.

   This is similar to calling `annotationlib.ForwardRef.evaluate`,
   but unlike that method, `evaluate_forward_ref` also
   recursively evaluates forward references nested within the type hint.

   See the documentation for `annotationlib.ForwardRef.evaluate` for
   the meaning of the *owner*, *globals*, *locals*, *type_params*, and *format* parameters.

   **Caution:**

      This function may execute arbitrary code contained in annotations.
      See `annotationlib-security` for more information.

   New in version 3.14

**`NoDefault`**

   A sentinel object used to indicate that a type parameter has no default
   value. For example:

```python
>>> T = TypeVar("T")
>>> T.__default__ is typing.NoDefault
True
>>> S = TypeVar("S", default=None)
>>> S.__default__ is None
True
```

   New in version 3.13

**`NoExtraItems`**

   A `sentinel` object used to indicate that a `TypedDict`
   does not have the *extra_items* class argument.

```python
>>> from typing import TypedDict, NoExtraItems
>>> class Point(TypedDict):
...     x: int
...     y: int
...
>>> Point.__extra_items__ is NoExtraItems
True
```

### Constant

**`TYPE_CHECKING`**

   A special constant that is assumed to be `True` by static
   type checkers. It's `False` at runtime.

   A module which is expensive to import, and which only contain types
   used for typing annotations, can be safely imported inside an
   `if TYPE_CHECKING:` block.  This prevents the module from actually
   being imported at runtime; annotations aren't eagerly evaluated
   (see `649`) so using undefined symbols in annotations is
   harmless--as long as you don't later examine them.
   Your static type analysis tool will set `TYPE_CHECKING` to
   `True` during static type analysis, which means the module will
   be imported and the types will be checked properly during such analysis.

   Usage:

```python
if TYPE_CHECKING:
    import expensive_mod

def fun(arg: expensive_mod.SomeType) -> None:
    local_var: expensive_mod.AnotherType = other_fun()
```

   If you occasionally need to examine type annotations at runtime
   which may contain undefined symbols, use
   `annotationlib.get_annotations` with a `format` parameter
   of `annotationlib.Format.STRING` or
   `annotationlib.Format.FORWARDREF` to safely retrieve the
   annotations without raising `NameError`.

   New in version 3.5.2

### Deprecated aliases

This module defines several deprecated aliases to pre-existing
standard library classes. These were originally included in the `typing`
module in order to support parameterizing these generic classes using `[]`.
However, the aliases became redundant in Python 3.9 when the
corresponding pre-existing classes were enhanced to support `[]` (see
`585`).

The redundant types are deprecated as of Python 3.9. However, while the aliases
may be removed at some point, removal of these aliases is not currently
planned. As such, no deprecation warnings are currently issued by the
interpreter for these aliases.

If at some point it is decided to remove these deprecated aliases, a
deprecation warning will be issued by the interpreter for at least two releases
prior to removal. The aliases are guaranteed to remain in the `typing` module
without deprecation warnings until at least Python 3.14.

Type checkers are encouraged to flag uses of the deprecated types if the
program they are checking targets a minimum Python version of 3.9 or newer.

#### Aliases to built-in types

**`Dict(dict, MutableMapping[KT, VT])`**

   Deprecated alias to `dict`.

   Note that to annotate arguments, it is preferred
   to use an abstract collection type such as `collections.abc.Mapping`
   rather than to use `dict` or `typing.Dict`.

   Deprecated since version 3.9
      `builtins.dict` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`List(list, MutableSequence[T])`**

   Deprecated alias to `list`.

   Note that to annotate arguments, it is preferred
   to use an abstract collection type such as
   `collections.abc.Sequence` or `collections.abc.Iterable`
   rather than to use `list` or `typing.List`.

   Deprecated since version 3.9
      `builtins.list` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Set(set, MutableSet[T])`**

   Deprecated alias to `builtins.set`.

   Note that to annotate arguments, it is preferred
   to use an abstract collection type such as `collections.abc.Set`
   rather than to use `set` or `typing.Set`.

   Deprecated since version 3.9
      `builtins.set` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`FrozenSet(frozenset, AbstractSet[T_co])`**

   Deprecated alias to `builtins.frozenset`.

   Deprecated since version 3.9
      `builtins.frozenset`
      now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Tuple`**

   Deprecated alias for `tuple`.

   `tuple` and `Tuple` are special-cased in the type system; see
   `annotating-tuples` for more details.

   Deprecated since version 3.9
      `builtins.tuple` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Type(Generic[CT_co])`**

   Deprecated alias to `type`.

   See `type-of-class-objects` for details on using `type` or
   `typing.Type` in type annotations.

   New in version 3.5.2

   Deprecated since version 3.9
      `builtins.type` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

#### Aliases to types in `collections`

**`DefaultDict(collections.defaultdict, MutableMapping[KT, VT])`**

   Deprecated alias to `collections.defaultdict`.

   New in version 3.5.2

   Deprecated since version 3.9
      `collections.defaultdict` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`OrderedDict(collections.OrderedDict, MutableMapping[KT, VT])`**

   Deprecated alias to `collections.OrderedDict`.

   New in version 3.7.2

   Deprecated since version 3.9
      `collections.OrderedDict` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`ChainMap(collections.ChainMap, MutableMapping[KT, VT])`**

   Deprecated alias to `collections.ChainMap`.

   New in version 3.6.1

   Deprecated since version 3.9
      `collections.ChainMap` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Counter(collections.Counter, Dict[T, int])`**

   Deprecated alias to `collections.Counter`.

   New in version 3.6.1

   Deprecated since version 3.9
      `collections.Counter` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Deque(deque, MutableSequence[T])`**

   Deprecated alias to `collections.deque`.

   New in version 3.6.1

   Deprecated since version 3.9
      `collections.deque` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

#### Aliases to other concrete types

**`Pattern`**

           Match

   Deprecated aliases corresponding to the return types from
   `re.compile` and `re.search`.

   These types (and the corresponding functions) are generic over
   `AnyStr`. `Pattern` can be specialised as `Pattern[str]` or
   `Pattern[bytes]`; `Match` can be specialised as `Match[str]` or
   `Match[bytes]`.

   Deprecated since version 3.9
      Classes `Pattern` and `Match` from `re` now support `[]`.
      See `585` and `types-genericalias`.

**`Text`**

   Deprecated alias for `str`.

   `Text` is provided to supply a forward
   compatible path for Python 2 code: in Python 2, `Text` is an alias for
   `unicode`.

   Use `Text` to indicate that a value must contain a unicode string in
   a manner that is compatible with both Python 2 and Python 3:

```python
def add_unicode_checkmark(text: Text) -> Text:
    return text + u' \u2713'
```

   New in version 3.5.2

   Deprecated since version 3.11
      Python 2 is no longer supported, and most type checkers also no longer
      support type checking Python 2 code. Removal of the alias is not
      currently planned, but users are encouraged to use
      `str` instead of `Text`.

#### Aliases to container ABCs in `collections.abc`

**`AbstractSet(Collection[T_co])`**

   Deprecated alias to `collections.abc.Set`.

   Deprecated since version 3.9
      `collections.abc.Set` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`ByteString(Sequence[int])`**

   Deprecated alias to `collections.abc.ByteString`.

   Use `isinstance(obj, collections.abc.Buffer)` to test if `obj`
   implements the `buffer protocol` at runtime. For use in
   type annotations, either use `collections.abc.Buffer` or a union
   that explicitly specifies the types your code supports (e.g.,
   `bytes | bytearray | memoryview`).

   `ByteString` was originally intended to be an abstract class that
   would serve as a supertype of both `bytes` and `bytearray`.
   However, since the ABC never had any methods, knowing that an object was an
   instance of `ByteString` never actually told you anything useful
   about the object. Other common buffer types such as `memoryview` were
   also never understood as subtypes of `ByteString` (either at runtime
   or by static type checkers).

   See `PEP 688` for more details.

**`Collection(Sized, Iterable[T_co], Container[T_co])`**

   Deprecated alias to `collections.abc.Collection`.

   New in version 3.6

   Deprecated since version 3.9
      `collections.abc.Collection` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Container(Generic[T_co])`**

   Deprecated alias to `collections.abc.Container`.

   Deprecated since version 3.9
      `collections.abc.Container` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`ItemsView(MappingView, AbstractSet[tuple[KT_co, VT_co]])`**

   Deprecated alias to `collections.abc.ItemsView`.

   Deprecated since version 3.9
      `collections.abc.ItemsView` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`KeysView(MappingView, AbstractSet[KT_co])`**

   Deprecated alias to `collections.abc.KeysView`.

   Deprecated since version 3.9
      `collections.abc.KeysView` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Mapping(Collection[KT], Generic[KT, VT_co])`**

   Deprecated alias to `collections.abc.Mapping`.

   Deprecated since version 3.9
      `collections.abc.Mapping` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`MappingView(Sized)`**

   Deprecated alias to `collections.abc.MappingView`.

   Deprecated since version 3.9
      `collections.abc.MappingView` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`MutableMapping(Mapping[KT, VT])`**

   Deprecated alias to `collections.abc.MutableMapping`.

   Deprecated since version 3.9
      `collections.abc.MutableMapping`
      now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`MutableSequence(Sequence[T])`**

   Deprecated alias to `collections.abc.MutableSequence`.

   Deprecated since version 3.9
      `collections.abc.MutableSequence`
      now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`MutableSet(AbstractSet[T])`**

   Deprecated alias to `collections.abc.MutableSet`.

   Deprecated since version 3.9
      `collections.abc.MutableSet` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Sequence(Reversible[T_co], Collection[T_co])`**

   Deprecated alias to `collections.abc.Sequence`.

   Deprecated since version 3.9
      `collections.abc.Sequence` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`ValuesView(MappingView, Collection[_VT_co])`**

   Deprecated alias to `collections.abc.ValuesView`.

   Deprecated since version 3.9
      `collections.abc.ValuesView` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

#### Aliases to asynchronous ABCs in `collections.abc`

**`Coroutine(Awaitable[ReturnType], Generic[YieldType, SendType, ReturnType])`**

   Deprecated alias to `collections.abc.Coroutine`.

   See `annotating-generators-and-coroutines`
   for details on using `collections.abc.Coroutine`
   and `typing.Coroutine` in type annotations.

   New in version 3.5.3

   Deprecated since version 3.9
      `collections.abc.Coroutine` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`AsyncGenerator(AsyncIterator[YieldType], Generic[YieldType, SendType])`**

   Deprecated alias to `collections.abc.AsyncGenerator`.

   See `annotating-generators-and-coroutines`
   for details on using `collections.abc.AsyncGenerator`
   and `typing.AsyncGenerator` in type annotations.

   New in version 3.6.1

   Deprecated since version 3.9
      `collections.abc.AsyncGenerator`
      now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

   Changed in version 3.13
      The `SendType` parameter now has a default.

**`AsyncIterable(Generic[T_co])`**

   Deprecated alias to `collections.abc.AsyncIterable`.

   New in version 3.5.2

   Deprecated since version 3.9
      `collections.abc.AsyncIterable` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`AsyncIterator(AsyncIterable[T_co])`**

   Deprecated alias to `collections.abc.AsyncIterator`.

   New in version 3.5.2

   Deprecated since version 3.9
      `collections.abc.AsyncIterator` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Awaitable(Generic[T_co])`**

   Deprecated alias to `collections.abc.Awaitable`.

   New in version 3.5.2

   Deprecated since version 3.9
      `collections.abc.Awaitable` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

#### Aliases to other ABCs in `collections.abc`

**`Iterable(Generic[T_co])`**

   Deprecated alias to `collections.abc.Iterable`.

   Deprecated since version 3.9
      `collections.abc.Iterable` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Iterator(Iterable[T_co])`**

   Deprecated alias to `collections.abc.Iterator`.

   Deprecated since version 3.9
      `collections.abc.Iterator` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Callable`**

   Deprecated alias to `collections.abc.Callable`.

   See `annotating-callables` for details on how to use
   `collections.abc.Callable` and `typing.Callable` in type annotations.

   Deprecated since version 3.9
      `collections.abc.Callable` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

   Changed in version 3.10
      `Callable` now supports `ParamSpec` and `Concatenate`.
      See `612` for more details.

**`Generator(Iterator[YieldType], Generic[YieldType, SendType, ReturnType])`**

   Deprecated alias to `collections.abc.Generator`.

   See `annotating-generators-and-coroutines`
   for details on using `collections.abc.Generator`
   and `typing.Generator` in type annotations.

   Deprecated since version 3.9
      `collections.abc.Generator` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

   Changed in version 3.13
      Default values for the send and return types were added.

**`Hashable`**

   Deprecated alias to `collections.abc.Hashable`.

   Deprecated since version 3.12
      Use `collections.abc.Hashable` directly instead.

**`Reversible(Iterable[T_co])`**

   Deprecated alias to `collections.abc.Reversible`.

   Deprecated since version 3.9
      `collections.abc.Reversible` now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

**`Sized`**

   Deprecated alias to `collections.abc.Sized`.

   Deprecated since version 3.12
      Use `collections.abc.Sized` directly instead.

#### Aliases to `contextlib` ABCs

**`ContextManager(Generic[T_co, ExitT_co])`**

   Deprecated alias to `contextlib.AbstractContextManager`.

   The first type parameter, `T_co`, represents the type returned by
   the `object.__enter__` method. The optional second type parameter, `ExitT_co`,
   which defaults to `bool | None`, represents the type returned by the
   `object.__exit__` method.

   New in version 3.5.4

   Deprecated since version 3.9
      `contextlib.AbstractContextManager`
      now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

   Changed in version 3.13
      Added the optional second type parameter, `ExitT_co`.

**`AsyncContextManager(Generic[T_co, AExitT_co])`**

   Deprecated alias to `contextlib.AbstractAsyncContextManager`.

   The first type parameter, `T_co`, represents the type returned by
   the `object.__aenter__` method. The optional second type parameter, `AExitT_co`,
   which defaults to `bool | None`, represents the type returned by the
   `object.__aexit__` method.

   New in version 3.6.2

   Deprecated since version 3.9
      `contextlib.AbstractAsyncContextManager`
      now supports subscripting (`[]`).
      See `585` and `types-genericalias`.

   Changed in version 3.13
      Added the optional second type parameter, `AExitT_co`.

---
Source: Python documentation, https://docs.python.org/3/library/typing.html. Licence: PSF License 2, examples 0BSD.
