# Lint Levels: deny

A 'deny' lint produces an error if you violate it. For example, this code
runs into the `arithmetic_overflow` lint.

```rust
fn main() {
    100u8 << 10;
}
```

```bash
$ rustc main.rs
error: this arithmetic operation will overflow
 --> main.rs:2:5
  |
2 |     100u8 << 10;
  |     ^^^^^^^^^^^ attempt to shift left by `10_i32`, which would overflow
  |
  = note: `#[deny(arithmetic_overflow)]` on by default
```

What's the difference between an error from a lint and a regular old error?
Lints are configurable via levels, so in a similar way to 'allow' lints,
warnings that are 'deny' by default let you allow them. Similarly, you may
wish to set up a lint that is `warn` by default to produce an error instead.
This lint level gives you that.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/lints/levels.html. Licence: MIT or Apache-2.0.
