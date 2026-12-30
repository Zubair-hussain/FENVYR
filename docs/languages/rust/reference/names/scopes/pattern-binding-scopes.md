# Scopes: Pattern binding scopes

The scope of a local variable [pattern] binding depends on where it is used:

* [`let` statement] bindings range from just after the `let` statement until the end of the block where it is declared.
* [Function parameter] bindings are within the body of the function.
* [Closure parameter] bindings are within the closure body.
* [`for`] bindings are within the loop body.
* [`if let`] and [`while let`] bindings are valid in the following conditions as well as the consequent block.
* [`match` arms] bindings are within the [match guard] and the match arm expression.
* [`match` guard `let`] bindings are valid in the following guard conditions and the match arm expression.

Local variable scopes do not extend into item declarations.

### Pattern binding shadowing

Pattern bindings are allowed to shadow any name in scope with the following exceptions which are an error:

* [Const generic parameters]
* [Static items]
* [Const items]
* Constructors for [structs] and [enums]

The following example illustrates how local bindings can shadow item declarations:

```rust
fn shadow_example() {
    // Since there are no local variables in scope yet, this resolves to the function.
    foo(); // prints `function`
    let foo = || println!("closure");
    fn foo() { println!("function"); }
    // This resolves to the local closure since it shadows the item.
    foo(); // prints `closure`
}
```

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/names/scopes.html. Licence: MIT or Apache-2.0.
