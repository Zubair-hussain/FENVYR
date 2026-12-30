# Special types and traits: PhantomData<T>

[`std::marker::PhantomData<T>`] is a [zero-sized], [1-aligned] type that is considered to own a `T` for the purposes of [variance], [drop check], and [auto traits](#auto-traits).

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/special-types-and-traits.html. Licence: MIT or Apache-2.0.
