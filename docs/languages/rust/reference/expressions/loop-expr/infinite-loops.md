# Loops and other breakable expressions: Infinite loops

```grammar
InfiniteLoopExpression -> `loop` BlockExpression
```

A `loop` expression repeats execution of its body continuously: `loop { println!("I live."); }`.

A `loop` expression without an associated `break` expression is [diverging] and has type [`!`].

A `loop` expression containing associated [`break` expression(s)](#break-expressions) may terminate, and must have type compatible with the value of the `break` expression(s).

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/expressions/loop-expr.html. Licence: MIT or Apache-2.0.
