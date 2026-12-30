# Enumerations: Zero-variant enums

Enums with zero variants are known as *zero-variant enums*. As they have no valid values, they cannot be instantiated.

```rust
enum ZeroVariants {}
```

Zero-variant enums are equivalent to the [never type], but they cannot be coerced into other types.

```rust
enum ZeroVariants {}
let x: ZeroVariants = panic!();
let y: u32 = x; // mismatched type error
```

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/items/enumerations.html. Licence: MIT or Apache-2.0.
