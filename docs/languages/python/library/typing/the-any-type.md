# typing --- Support for type hints: The Any type

A special kind of type is `Any`. A static type checker will treat
every type as assignable to `Any` and `Any` as assignable to
every type.

This means that it is possible to perform any operation or method call on a
value of type `Any` and assign it to any variable:

```python
from typing import Any

a: Any = None
a = []          # OK
a = 2           # OK

s: str = ''
s = a           # OK

def foo(item: Any) -> int:
    # Passes type checking; 'item' could be any type,
    # and that type might have a 'bar' method
    item.bar()
    ...
```

Notice that no type checking is performed when assigning a value of type
`Any` to a more precise type. For example, the static type checker did
not report an error when assigning `a` to `s` even though `s` was
declared to be of type `str` and receives an `int` value at
runtime!

Furthermore, all functions without a return type or parameter types will
implicitly default to using `Any`:

```python
def legacy_parser(text):
    ...
    return data

# A static type checker will treat the above
# as having the same signature as:
def legacy_parser(text: Any) -> Any:
    ...
    return data
```

This behavior allows `Any` to be used as an *escape hatch* when you
need to mix dynamically and statically typed code.

Contrast the behavior of `Any` with the behavior of `object`.
Similar to `Any`, every type is a subtype of `object`. However,
unlike `Any`, the reverse is not true: `object` is *not* a
subtype of every other type.

That means when the type of a value is `object`, a type checker will
reject almost all operations on it, and assigning it to a variable (or using
it as a return value) of a more specialized type is a type error. For example:

```python
def hash_a(item: object) -> int:
    # Fails type checking; an object does not have a 'magic' method.
    item.magic()
    ...

def hash_b(item: Any) -> int:
    # Passes type checking
    item.magic()
    ...

# Passes type checking, since ints and strs are subclasses of object
hash_a(42)
hash_a("foo")

# Passes type checking, since Any is assignable to all types
hash_b(42)
hash_b("foo")
```

Use `object` to indicate that a value could be any type in a typesafe
manner. Use `Any` to indicate that a value is dynamically typed.

---
Source: Python documentation, https://docs.python.org/3/library/typing.html. Licence: PSF License 2, examples 0BSD.
