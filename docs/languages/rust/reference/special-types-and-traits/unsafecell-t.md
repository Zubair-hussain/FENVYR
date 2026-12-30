# Special types and traits: UnsafeCell<T>

[`std::cell::UnsafeCell<T>`] is used for [interior mutability]. It ensures that the compiler doesn't perform optimisations that are incorrect for such types.

It also ensures that [`static` items] which have a type with interior mutability aren't placed in memory marked as read only.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/special-types-and-traits.html. Licence: MIT or Apache-2.0.
