# Unions: Initialization of a union

A value of a union type can be created using the same syntax that is used for struct types, except that it must specify exactly one field:

```rust
union MyUnion { f1: u32, f2: f32 }

let u = MyUnion { f1: 1 };
```

The expression above creates a value of type `MyUnion` and initializes the storage using field `f1`. The union can be accessed using the same syntax as struct fields:

```rust
union MyUnion { f1: u32, f2: f32 }

let u = MyUnion { f1: 1 };
let f = unsafe { u.f1 };
```

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/items/unions.html. Licence: MIT or Apache-2.0.
