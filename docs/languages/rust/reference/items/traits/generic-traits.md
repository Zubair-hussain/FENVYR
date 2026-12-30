# Traits: Generic traits

Type parameters can be specified for a trait to make it generic. These appear after the trait name, using the same syntax used in [generic functions].

```rust
trait Seq<T> {
    fn len(&self) -> u32;
    fn elt_at(&self, n: u32) -> T;
    fn iter<F>(&self, f: F) where F: Fn(T);
}
```

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/items/traits.html. Licence: MIT or Apache-2.0.
