# Block expressions: unsafe blocks

```grammar
UnsafeBlockExpression -> `unsafe` BlockExpression
```

_See [`unsafe` blocks] for more information on when to use `unsafe`_.

A block of code can be prefixed with the `unsafe` keyword to permit [unsafe operations]. Examples:

```rust
unsafe {
    let b = [13u8, 17u8];
    let a = &b[0] as *const u8;
    assert_eq!(*a, 13);
    assert_eq!(*a.offset(1), 17);
}

unsafe fn an_unsafe_fn() -> i32 { 10 }
let a = unsafe { an_unsafe_fn() };
```

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/expressions/block-expr.html. Licence: MIT or Apache-2.0.
