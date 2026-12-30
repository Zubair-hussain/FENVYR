# Logical operators

Logical operators apply to boolean values
and yield a result of the same type as the operands.
The left operand is evaluated, and then the right if the condition requires it.

```go
&&    conditional AND    p && q  is  "if p then q else false"
||    conditional OR     p || q  is  "if p then true else q"
!     NOT                !p      is  "not p"
```

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
