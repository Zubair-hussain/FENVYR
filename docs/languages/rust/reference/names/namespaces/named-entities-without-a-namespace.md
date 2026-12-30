# Namespaces: Named entities without a namespace

The following entities have explicit names, but the names are not a part of any specific namespace.

### Fields

Even though struct, enum, and union fields are named, the named fields do not live in an explicit namespace. They can only be accessed via a [field expression], which only inspects the field names of the specific type being accessed.

### Use declarations

A [use declaration] has named aliases that it imports into scope, but the `use` item itself does not belong to a specific namespace. Instead, it can introduce aliases into multiple namespaces, depending on the item kind being imported.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/names/namespaces.html. Licence: MIT or Apache-2.0.
