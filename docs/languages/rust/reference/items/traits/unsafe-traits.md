# Traits: Unsafe traits

Traits items that begin with the `unsafe` keyword indicate that *implementing* the trait may be [unsafe]. It is safe to use a correctly implemented unsafe trait. The [trait implementation] must also begin with the `unsafe` keyword.

[`Sync`] and [`Send`] are examples of unsafe traits.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/items/traits.html. Licence: MIT or Apache-2.0.
