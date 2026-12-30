# Loops and other breakable expressions

```grammar
LoopExpression ->
    LoopLabel? (
        InfiniteLoopExpression
      | PredicateLoopExpression
      | IteratorLoopExpression
      | LabelBlockExpression
    )
```

Rust supports four loop expressions:

*   A [`loop` expression](#infinite-loops) denotes an infinite loop.
*   A [`while` expression](#predicate-loops) loops until a predicate is false.
*   A [`for` expression](#iterator-loops) extracts values from an iterator, looping until the iterator is empty.
*   A [labeled block expression][expr.loop.block-labels] runs a loop exactly once, but allows exiting the loop early with `break`.

All four types of loop support [`break` expressions](#break-expressions), and [labels](#loop-labels).

All except labeled block expressions support [`continue` expressions](#continue-expressions).

Only `loop` and labeled block expressions support [evaluation to non-trivial values](#break-and-loop-values).

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/expressions/loop-expr.html. Licence: MIT or Apache-2.0.
