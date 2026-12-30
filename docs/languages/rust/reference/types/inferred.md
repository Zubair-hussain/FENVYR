# Inferred type

```grammar
InferredType -> `_`
```

The inferred type asks the compiler to infer the type if possible based on the surrounding information available.

> [!EXAMPLE]
> The inferred type is often used in generic arguments:
>
> ```rust
> let x: Vec<_> = (0..10).collect();
> ```

The inferred type cannot be used in item signatures.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/types/inferred.html. Licence: MIT or Apache-2.0.
