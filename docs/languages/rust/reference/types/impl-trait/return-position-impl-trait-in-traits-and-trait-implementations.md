# Impl trait: Return-position impl Trait in traits and trait implementations

Functions in traits may also use `impl Trait` as a syntax for an anonymous associated type.

Every `impl Trait` in the return type of an associated function in a trait is desugared to an anonymous associated type. The return type that appears in the implementation's function signature is used to determine the value of the associated type.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/types/impl-trait.html. Licence: MIT or Apache-2.0.
