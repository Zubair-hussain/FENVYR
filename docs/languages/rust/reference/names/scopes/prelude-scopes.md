# Scopes: Prelude scopes

[Preludes] bring entities into scope of every module. The entities are not members of the module, but are implicitly queried during [name resolution].

The prelude names may be shadowed by declarations in a module.

The preludes are layered such that one shadows another if they contain entities of the same name. The order that preludes may shadow other preludes is the following where earlier entries may shadow later ones:

1. [Extern prelude]
2. [Tool prelude]
3. [`macro_use` prelude]
4. [Standard library prelude]
5. [Language prelude]

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/names/scopes.html. Licence: MIT or Apache-2.0.
