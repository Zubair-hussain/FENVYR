# IncDec statements

The "++" and "--" statements increment or decrement their operands
by the untyped constant `1`.
As with an assignment, the operand must be addressable
or a map index expression.

```go
IncDecStmt = Expression ( "++" | "--" ) .
```

The following assignment statements are semantically
equivalent:

```go
IncDec statement    Assignment
x++                 x += 1
x--                 x -= 1
```

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
