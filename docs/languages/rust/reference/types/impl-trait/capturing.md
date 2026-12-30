# Impl trait: Capturing

Behind each return-position `impl Trait` abstract type is some hidden concrete type.  For this concrete type to use a generic parameter, that generic parameter must be *captured* by the abstract type.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/types/impl-trait.html. Licence: MIT or Apache-2.0.
