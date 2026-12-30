# Constant evaluation: Const context

[const context]: #const-context

A _const context_ is one of the following:

* [Array type length expressions]

* [Array repeat length expressions][array expressions]

* The initializer of
  * [constants]
  * [statics]
  * [enum discriminants]

* A [const generic argument]

* A [const block]

Array type length expressions, array repeat length expressions, and const generic arguments are restricted in their use of outer generic parameters: such an expression must either be a single const generic parameter, or an expression that does not reference any generic parameters.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/const_eval.html. Licence: MIT or Apache-2.0.
