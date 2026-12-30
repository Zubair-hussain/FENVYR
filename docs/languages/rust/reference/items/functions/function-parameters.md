# Functions: Function parameters

Function parameters are irrefutable [patterns], so any pattern that is valid in an else-less `let` binding is also valid as a parameter:

```rust
fn first((value, _): (i32, i32)) -> i32 { value }
```

If the first parameter is a [SelfParam], this indicates that the function is a [method].

Functions with a self parameter may only appear as an [associated function] in a [trait] or [implementation].

A parameter with the `...` token indicates a [C-variadic function] and may only be used as the last parameter. In a function declaration in an [`extern` block], the C-variadic parameter may have a pattern, such as `ap: ...`, and in a [C-variadic function] definition or C-variadic associated function declaration in a trait definition, the pattern is mandatory.

```rust
unsafe extern "C" {
    unsafe fn f1(...);
    unsafe fn f2(ap: ...);
}

unsafe extern "C" fn f3(ap: ...) {}

trait Tr {
    unsafe extern "C" fn f4(ap: ...);
}
```

```rust
unsafe extern "C" fn f(...) {} // ERROR: Missing pattern.
```

```rust
trait Tr {
    unsafe extern "C" fn f(...); // ERROR: Missing pattern.
}
```

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/items/functions.html. Licence: MIT or Apache-2.0.
