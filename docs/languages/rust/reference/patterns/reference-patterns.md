# Patterns: Reference patterns

```grammar
ReferencePattern -> (`&`|`&&`) `mut`? PatternWithoutModernRange
```

Reference patterns dereference the pointers that are being matched and, thus, borrow them.

For example, these two matches on `x: &i32` are equivalent:

```rust
let int_reference = &3;

let a = match *int_reference { 0 => "zero", _ => "some" };
let b = match int_reference { &0 => "zero", _ => "some" };

assert_eq!(a, b);
```

The grammar production for reference patterns has to match the token `&&` to match a reference to a reference because it is a token by itself, not two `&` tokens.

Adding the `mut` keyword dereferences a mutable reference. The mutability must match the mutability of the reference.

Reference patterns are always irrefutable.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/patterns.html. Licence: MIT or Apache-2.0.
