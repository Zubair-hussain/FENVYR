# Special types and traits: MaybeUninit<T>

[`MaybeUninit<T>`] is a type for values that are laid out like a `T` but need not be a valid `T`. This is useful when allocating and writing to memory intended for `T` values before that memory holds a valid `T`, as when initializing such values in place.

A value of type [`MaybeUninit<T>`] is always [valid], regardless of any validity requirements for a value of type `T`.

[`MaybeUninit<T>`] is guaranteed to have the same [size], [alignment], and [ABI] as `T`.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/special-types-and-traits.html. Licence: MIT or Apache-2.0.
