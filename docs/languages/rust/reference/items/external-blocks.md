# External blocks

```grammar
ExternBlock ->
    `unsafe`?[^unsafe-2024] `extern` Abi? `{`
        InnerAttribute*
        ExternalItem*
    `}`

ExternalItem ->
    OuterAttribute* (
        MacroInvocationSemi
      | Visibility? StaticItem
      | Visibility? Function
    )
```

[^unsafe-2024]: Starting with the 2024 Edition, the `unsafe` keyword is required semantically.

External blocks provide _declarations_ of items that are not _defined_ in the current crate and are the basis of Rust's foreign function interface. These are akin to unchecked imports.

Two kinds of item _declarations_ are allowed in external blocks: [functions] and [statics].

Calling unsafe functions or accessing unsafe statics that are declared in external blocks is only allowed in an [`unsafe` context].

The external block defines its functions and statics in the [value namespace] of the module or block where it is located.

The `unsafe` keyword is semantically required to appear before the `extern` keyword on external blocks.

> [!EDITION-2024]
> Prior to the 2024 edition, the `unsafe` keyword is optional. The `safe` and `unsafe` item qualifiers are only allowed if the external block itself is marked as `unsafe`.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/items/external-blocks.html. Licence: MIT or Apache-2.0.
