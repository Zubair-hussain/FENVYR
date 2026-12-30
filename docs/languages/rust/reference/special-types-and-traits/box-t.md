# Special types and traits: Box<T>

[`Box<T>`] has a few special features that Rust doesn't currently allow for user defined types.

* The [dereference operator] for `Box<T>` produces a place which can be [moved from]. This means that the `*` operator and the destructor of `Box<T>` are built-in to the language.

* [Methods] can take `Box<Self>` as a receiver.

* A trait may be implemented for `Box<T>` in the same crate as `T`, which the [orphan rules] prevent for other generic types.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/special-types-and-traits.html. Licence: MIT or Apache-2.0.
