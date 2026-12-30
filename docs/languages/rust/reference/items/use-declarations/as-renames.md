# Use declarations: as renames

The `as` keyword can be used to change the name of an imported entity. For example:

```rust
// Creates a non-public alias `bar` for the function `foo`.
use inner::foo as bar;

mod inner {
    pub fn foo() {}
}
```

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/items/use-declarations.html. Licence: MIT or Apache-2.0.
