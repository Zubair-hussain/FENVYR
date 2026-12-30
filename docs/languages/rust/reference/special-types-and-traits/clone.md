# Special types and traits: Clone

The [`Clone`] trait is a supertrait of `Copy`, so it also needs compiler generated implementations.

It is implemented by the compiler for the following types:

* Types with a built-in `Copy` implementation (see above)

* [Tuples] of `Clone` types

* [Closures] that only capture values of `Clone` types or capture no values from the environment

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/special-types-and-traits.html. Licence: MIT or Apache-2.0.
