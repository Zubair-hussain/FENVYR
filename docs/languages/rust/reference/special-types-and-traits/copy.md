# Special types and traits: Copy

The [`Copy`] trait changes the semantics of a type implementing it.

Values whose type implements `Copy` are copied rather than moved upon assignment.

`Copy` can only be implemented for types which do not implement `Drop`, and whose fields are all `Copy`. For enums, this means all fields of all variants have to be `Copy`. For unions, this means all variants have to be `Copy`.

`Copy` is implemented by the compiler for

* [Tuples] of `Copy` types

* [Function pointers]

* [Function items]

* [Closures] that capture no values or that only capture values of `Copy` types

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/special-types-and-traits.html. Licence: MIT or Apache-2.0.
