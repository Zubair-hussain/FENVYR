# typing --- Support for type hints: Type aliases

A type alias is defined using the `type` statement, which creates
an instance of `TypeAliasType`. In this example,
`Vector` and `list[float]` will be treated equivalently by static type
checkers:

```python
type Vector = list[float]

def scale(scalar: float, vector: Vector) -> Vector:
    return [scalar * num for num in vector]

# passes type checking; a list of floats qualifies as a Vector.
new_vector = scale(2.0, [1.0, -4.2, 5.4])
```

Type aliases are useful for simplifying complex type signatures. For example:

```python
from collections.abc import Sequence

type ConnectionOptions = dict[str, str]
type Address = tuple[str, int]
type Server = tuple[Address, ConnectionOptions]

def broadcast_message(message: str, servers: Sequence[Server]) -> None:
    ...

# The static type checker will treat the previous type signature as
# being exactly equivalent to this one.
def broadcast_message(
    message: str,
    servers: Sequence[tuple[tuple[str, int], dict[str, str]]]
) -> None:
    ...
```

The `type` statement is new in Python 3.12. For backwards
compatibility, type aliases can also be created through simple assignment:

```python
Vector = list[float]
```

Or marked with `TypeAlias` to make it explicit that this is a type alias,
not a normal variable assignment:

```python
from typing import TypeAlias

Vector: TypeAlias = list[float]
```

---
Source: Python documentation, https://docs.python.org/3/library/typing.html. Licence: PSF License 2, examples 0BSD.
