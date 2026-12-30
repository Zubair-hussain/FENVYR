# Clear

The built-in function `clear` takes an argument of map,
slice, or type parameter type,
and deletes or zeroes out all elements
[Go 1.21].

```go
Call        Argument type     Result

clear(m)    map[K]T           deletes all entries, resulting in an
                              empty map (len(m) == 0)

clear(s)    []T               sets all elements up to the length of
                              s to the zero value of T

clear(t)    type parameter    see below
```

If the type of the argument to `clear` is a
type parameter,
all types in its type set must be maps or slices, and `clear`
performs the operation corresponding to the actual type argument.

If the map or slice is `nil`, `clear` is a no-op.

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
