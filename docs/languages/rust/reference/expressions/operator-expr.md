# Operator expressions

```grammar
OperatorExpression ->
      BorrowExpression
    | DereferenceExpression
    | TryPropagationExpression
    | NegationExpression
    | ArithmeticOrLogicalExpression
    | ComparisonExpression
    | LazyBooleanExpression
    | TypeCastExpression
    | AssignmentExpression
    | CompoundAssignmentExpression
```

Operators are defined for built in types by the Rust language.

Many of the following operators can also be overloaded using traits in `std::ops` or `std::cmp`.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/expressions/operator-expr.html. Licence: MIT or Apache-2.0.
