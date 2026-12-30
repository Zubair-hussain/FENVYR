# Origins: Control Flow

### Why does Go not have the `?:` operator?

There is no ternary testing operation in Go.
You may use the following to achieve the same
result:

```
if expr {
    n = trueVal
} else {
    n = falseVal
}
```

The reason `?:` is absent from Go is that the language's designers
had seen the operation used too often to create impenetrably complex expressions.
The `if-else` form, although longer,
is unquestionably clearer.
A language needs only one conditional control flow construct.

---
Source: The Go project, https://go.dev/doc/faq. Licence: BSD 3-Clause, text CC BY 4.0.
