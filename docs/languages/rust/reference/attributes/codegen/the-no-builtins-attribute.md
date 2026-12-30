# Code generation attributes: The no_builtins attribute

The *`no_builtins` [attribute]* disables optimization of certain code patterns related to calls to library functions that are assumed to exist.

> [!EXAMPLE]
> ```rust
> #![no_builtins]
> ```

The `no_builtins` attribute uses the [MetaWord] syntax.

The `no_builtins` attribute can only be applied to the crate root.

Only the first use of the `no_builtins` attribute has effect.

> [!NOTE]
> `rustc` lints against any use following the first.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/attributes/codegen.html. Licence: MIT or Apache-2.0.
