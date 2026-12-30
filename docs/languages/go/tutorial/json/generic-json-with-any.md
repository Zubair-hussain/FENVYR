# Tutorial: Working with JSON: Generic JSON with any

The `any` type describes any Go type.
`any` is defined as `interface{}` (empty interface), which describes an interface with zero methods.
Every Go type implements at least zero methods and therefore satisfies the empty interface.

`any` serves as a general container type:

	var a any
	a = "a string"
	a = 2011
	a = 2.777

A type assertion accesses the underlying concrete type:

	r := a.(float64)
	fmt.Println("the circle's area", math.Pi*r*r)

Or, if the underlying type is unknown, a type switch determines the type:

	switch v := a.(type) {
	case int:
	    fmt.Println("twice a is", v*2)
	case float64:
	    fmt.Println("the reciprocal of a is", 1/v)
	case string:
	    h := len(v) / 2
	    fmt.Println("a swapped by halves is", v[h:]+v[:h])
	default:
	    // a isn't one of the types above
	}

The json package uses `map[string]any` and
`[]any` values to store arbitrary JSON objects and arrays;
it will happily unmarshal any valid JSON blob into a plain
`any` value.  The default concrete Go types are:

  - `bool` for JSON booleans,

  - `float64` for JSON numbers,

  - `string` for JSON strings, and

  - `nil` for JSON null.

---
Source: The Go project, https://go.dev/doc/tutorial/json. Licence: BSD 3-Clause, text CC BY 4.0.
