# Tutorial: Working with JSON: Encoding

To encode JSON data we use the [`Marshal`](/pkg/encoding/json/v2#Marshal) function.

```
func Marshal(in any, opts ...Options) (out []byte, err error)
```

Given the Go data structure, `Message`,

```
type Message struct {
	Name string
	Body string
	Time time.Time
}
```

and an instance of `Message`

```
m := Message{"Alice", "Hello", time.Date(2011, 1, 25, 0, 0, 0, 0, time.UTC)}
```

we can marshal a JSON-encoded version of m using `json.Marshal`:

```
b, err := json.Marshal(m)
```

If all is well, `err` will be `nil` and `b` will be a `[]byte` containing this JSON data:

```
b == []byte(`{"Name":"Alice","Body":"Hello","Time":"2011-01-25T00:00:00Z"}`)
```

Only data structures that can be represented as valid JSON will be encoded:

  - Pointers will be encoded as the values they point to (or `null` if the pointer is `nil`).

  - JSON objects only support strings as keys.
    Thus, to encode a Go map, it must have a key that encodes as a JSON string,
    such as `map[string]T` (where `T` is any Go type supported by the json
    package).

  - Channel, complex, and function types cannot be encoded.

  - Cyclic data structures are not supported.

  - [`Marshal`](/pkg/encoding/json/v2#Marshal) documents the full set of encoding semantics.

The json package only accesses the exported fields of struct types (those
that begin with an uppercase letter).
Therefore only the exported fields of a struct will be present in the JSON output.

---
Source: The Go project, https://go.dev/doc/tutorial/json. Licence: BSD 3-Clause, text CC BY 4.0.
