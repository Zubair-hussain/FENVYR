# Deletion of map elements

The built-in function `delete` removes the element with key
`k` from a map `m`. The
value `k` must be assignable
to the key type of `m`.

```go
delete(m, k)  // remove element m[k] from map m
```

If the type of `m` is a type parameter,
all types in that type set must be maps, and they must all have identical key types.

If the map `m` is `nil` or the element `m[k]`
does not exist, `delete` is a no-op.

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
