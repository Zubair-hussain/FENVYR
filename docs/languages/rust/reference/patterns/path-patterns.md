# Patterns: Path patterns

```grammar
PathPattern -> PathExpression
```

_Path patterns_ are patterns that refer either to constant values or to structs or enum variants that have no fields.

Unqualified path patterns can refer to:

* enum variants
* structs
* constants
* associated constants

Qualified path patterns can only refer to associated constants.

Path patterns are irrefutable when they refer to structs or an enum variant when the enum has only one variant or a constant whose type is irrefutable. They are refutable when they refer to refutable constants or enum variants for enums with multiple variants.

### Constant patterns

When a constant `C` of type `T` is used as a pattern, we first check that `T: PartialEq`.

Furthermore we require that the value of `C` *has (recursive) structural equality*, which is defined recursively as follows:

- Integers as well as `str`, `bool` and `char` values always have structural equality.

- Tuples, arrays, and slices have structural equality if all their fields/elements have structural equality. (In particular, `()` and `[]` always have structural equality.)

- References have structural equality if the value they point to has structural equality.

- A value of `struct` or `enum` type has structural equality if its `PartialEq` instance is derived via `#[derive(PartialEq)]`, and all fields (for enums: of the active variant) have structural equality.

- A raw pointer has structural equality if it was defined as a constant integer (and then cast/transmuted).

- A float value has structural equality if it is not a `NaN`.

- Nothing else has structural equality.

In particular, the value of `C` must be known at pattern-building time (which is pre-monomorphization). This means that associated consts that involve generic parameters cannot be used as patterns.

The value of `C` must not contain any references to mutable statics (`static mut` items or interior mutable `static` items) or `extern` statics.

After ensuring all conditions are met, the constant value is translated into a pattern, and now behaves exactly as-if that pattern had been written directly. In particular, it fully participates in exhaustiveness checking. (For raw pointers, constants are the only way to write such patterns. Only `_` is ever considered exhaustive for these types.)

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/patterns.html. Licence: MIT or Apache-2.0.
