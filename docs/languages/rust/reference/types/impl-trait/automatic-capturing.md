# Impl trait: Automatic capturing

Return-position `impl Trait` abstract types automatically capture all in-scope generic parameters, including generic type, const, and lifetime parameters (including higher-ranked ones).

> [!EDITION-2024]
> Before the 2024 edition, on free functions and on associated functions and methods of inherent impls, generic lifetime parameters that do not appear in the bounds of the abstract return type are not automatically captured.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/types/impl-trait.html. Licence: MIT or Apache-2.0.
