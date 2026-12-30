# Simple statements: The type statement

```python
type_stmt: 'type' `identifier` [`type_params`] "=" `expression`
```

The `type` statement declares a type alias, which is an instance
of `typing.TypeAliasType`.

For example, the following statement creates a type alias:

```python
type Point = tuple[float, float]
```

This code is roughly equivalent to:

```python
annotation-def VALUE_OF_Point():
    return tuple[float, float]
Point = typing.TypeAliasType("Point", VALUE_OF_Point())
```

`annotation-def` indicates an `annotation scope`, which behaves
mostly like a function, but with several small differences.

The value of the
type alias is evaluated in the annotation scope. It is not evaluated when the
type alias is created, but only when the value is accessed through the type alias's
`__value__` attribute (see `lazy-evaluation`).
This allows the type alias to refer to names that are not yet defined.

Type aliases may be made generic by adding a `type parameter list`
after the name. See `generic-type-aliases` for more.

`type` is a `soft keyword`.

New in version 3.12

**See also:**

   `695` - Type Parameter Syntax
      Introduced the `type` statement and syntax for
      generic classes and functions.

---
Source: Python documentation, https://docs.python.org/3/reference/simple_stmts.html. Licence: PSF License 2, examples 0BSD.
