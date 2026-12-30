# Conditional compilation

```grammar
ConfigurationPredicate ->
      ConfigurationOption
    | ConfigurationAll
    | ConfigurationAny
    | ConfigurationNot
    | `true`
    | `false`

ConfigurationOption ->
    IDENTIFIER ( `=` ( STRING_LITERAL | RAW_STRING_LITERAL ) )?

ConfigurationAll ->
    `all` `(` ConfigurationPredicateList? `)`

ConfigurationAny ->
    `any` `(` ConfigurationPredicateList? `)`

ConfigurationNot ->
    `not` `(` ConfigurationPredicate `)`

ConfigurationPredicateList ->
    ConfigurationPredicate (`,` ConfigurationPredicate)* `,`?
```

*Conditionally compiled source code* is source code that is compiled only under certain conditions.

Source code can be made conditionally compiled using the [`cfg`] and [`cfg_attr`] [attributes] and the built-in [`cfg!`] and [`cfg_select!`] [macros].

Whether to compile can depend on the target architecture of the compiled crate, arbitrary values passed to the compiler, and other things further described below.

Each form of conditional compilation takes a _configuration predicate_ that evaluates to true or false. The predicate is one of the following:

* A configuration option. The predicate is true if the option is set, and false if it is unset.

* `all()` with a comma-separated list of configuration predicates. It is true if all of the given predicates are true, or if the list is empty.

* `any()` with a comma-separated list of configuration predicates. It is true if at least one of the given predicates is true. If there are no predicates, it is false.

* `not()` with a configuration predicate. It is true if its predicate is false and false if its predicate is true.

* `true` or `false` literals, which are always true or false respectively.

_Configuration options_ are either names or key-value pairs, and are either set or unset.

Names are written as a single identifier, such as `unix`.

Key-value pairs are written as an identifier, `=`, and then a string, such as `target_arch = "x86_64"`.

> [!NOTE]
> Whitespace around the `=` is ignored, so `foo="bar"` and `foo = "bar"` are equivalent.

Keys do not need to be unique. For example, both `feature = "std"` and `feature = "serde"` can be set at the same time.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/conditional-compilation.html. Licence: MIT or Apache-2.0.
