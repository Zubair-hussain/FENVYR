# Loops and other breakable expressions: continue expressions

```grammar
ContinueExpression -> `continue` LIFETIME_OR_LABEL?
```

When `continue` is encountered, the current iteration of the associated loop body is immediately terminated, returning control to the loop *head*.

A `continue` expression is [diverging] and has a type of [`!`].

In the case of a `while` loop, the head is the conditional operands controlling the loop.

In the case of a `for` loop, the head is the call-expression controlling the loop.

Like `break`, `continue` is normally associated with the innermost enclosing loop, but `continue 'label` may be used to specify the loop affected.

A `continue` expression is only permitted in the body of a loop.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/expressions/loop-expr.html. Licence: MIT or Apache-2.0.
