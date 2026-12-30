# `match` expressions: Match guard chains

Multiple guard condition operands can be separated with `&&`.

> [!EXAMPLE]
> ```rust
> # let foo = Some([123]);
> # let already_checked = false;
> match foo {
>     Some(xs) if let [single] = xs && !already_checked => { dbg!(single); }
>     _ => {}
> }
> ```

Similar to a `&&` [LazyBooleanExpression], each operand is evaluated from left-to-right until an operand evaluates as `false` or a `let` match fails, in which case the subsequent operands are not evaluated.

The bindings of each `let` pattern are put into scope to be available for the next condition operand and the match arm body.

If any guard condition operand is a `let` pattern, then none of the condition operands can be a `||` [lazy boolean operator expression][expr.bool-logic] due to ambiguity and precedence with the `let` scrutinee.

> [!EXAMPLE]
> If a `||` expression is needed, then parentheses can be used. For example:
>
> ```rust
> # let foo = Some([123]);
> match foo {
>     Some(xs) if let [x] = xs
>         // Parentheses are required here.
>         && (x < -100 || x > 20) => {}
>     _ => {}
> }
> ```

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/expressions/match-expr.html. Licence: MIT or Apache-2.0.
