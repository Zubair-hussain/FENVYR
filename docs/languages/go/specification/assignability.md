# Assignability

A value `x` of type `V` is assignable to a variable of type `T`
("`x` is assignable to `T`") if one of the following conditions applies:

- `V` and `T` are identical.

- `V` and `T` have identical
underlying types
but are not type parameters and at least one of `V`
or `T` is not a named type.

- `V` and `T` are channel types with
identical element types, `V` is a bidirectional channel,
and at least one of `V` or `T` is not a named type.

- `T` is an interface type, but not a type parameter, and
`x` implements `T`.

- `x` is a literal value of the form `{ … }` of a
composite literal and `T x` is a
valid composite literal of type `T`.

- `x` is a (possibly partially instantiated) generic function, `T`
is a function type, and any type arguments not provided explicitly for `x`
can be inferred such that (after full instantiation)
`x` and `T` have identical underlying types.

- `x` is the predeclared identifier `nil` and `T`
is a pointer, function, slice, map, channel, or interface type,
but not a type parameter.

- `x` is an untyped constant
representable
by a value of type `T`.

Additionally, if `x`'s type `V` or `T` are type parameters, `x`
is assignable to a variable of type `T` if one of the following conditions applies:

- `x` is the predeclared identifier `nil`, `T` is
a type parameter, and `x` is assignable to each type in
`T`'s type set.

- `V` is not a named type, `T` is
a type parameter, and `x` is assignable to each type in
`T`'s type set.

- `V` is a type parameter and `T` is not a named type,
and values of each type in `V`'s type set are assignable
to `T`.

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
