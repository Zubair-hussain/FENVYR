# Type layout: Array layout

An array of `[T; N]` has a size of `size_of::<T>() * N` and the same alignment of `T`. Arrays are laid out so that the zero-based `nth` element of the array is offset from the start of the array by `n * size_of::<T>()` bytes.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/type-layout.html. Licence: MIT or Apache-2.0.
