# Scopes: Item scopes

The name of an [item][items] declared directly in a [module] has a scope that extends from the start of the module to the end of the module. These items are also members of the module and can be referred to with a [path] leading from their module.

The name of an item declared as a [statement] has a scope that extends from the start of the block the item statement is in until the end of the block.

It is an error to introduce an item with a duplicate name of another item in the same [namespace] within the same module or block. [Asterisk glob imports] have special behavior for dealing with duplicate names and shadowing, see the linked chapter for more details.

Items in a module may shadow items in a [prelude](#prelude-scopes).

Item names from outer modules are not in scope within a nested module. A [path] may be used to refer to an item in another module.

### Associated item scopes

[Associated items] are not scoped and can only be referred to by using a [path] leading from the type or trait they are associated with. [Methods] can also be referred to via [call expressions].

Similar to items within a module or block,  it is an error to introduce an item within a trait or implementation that is a duplicate of another item in the trait or impl in the same namespace.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/names/scopes.html. Licence: MIT or Apache-2.0.
