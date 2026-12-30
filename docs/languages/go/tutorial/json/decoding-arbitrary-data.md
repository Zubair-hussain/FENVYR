# Tutorial: Working with JSON: Decoding arbitrary data

Consider this JSON data, stored in the variable `b`:

```
b := []byte(`{"Name":"Wednesday","Age":6,"Parents":["Gomez","Morticia"]}`)
```

Without knowing this data's structure, we can decode it into an `any` value with `Unmarshal`:

```
var f any
err := json.Unmarshal(b, &f)
```

At this point the Go value in `f` would be a map whose keys are strings
and whose values are themselves stored as `any` values:

```
f = map[string]any{
	"Name": "Wednesday",
	"Age":  6,
	"Parents": []any{
		"Gomez",
		"Morticia",
	},
}
```

To access this data we can use a type assertion to access `f`'s underlying `map[string]any`:

```
m := f.(map[string]any)
```

We can then iterate through the map with a range statement and use a type
switch to access its values as their concrete types:

```
for k, v := range m {
	switch vv := v.(type) {
	case string:
		fmt.Println(k, "is string", vv)
	case float64:
		fmt.Println(k, "is float64", vv)
	case []any:
		fmt.Println(k, "is an array:")
		for i, u := range vv {
			fmt.Println(i, u)
		}
	default:
		fmt.Println(k, "is of a type I don't know how to handle")
	}
}
```

In this way you can work with unknown JSON data while still enjoying the benefits of type safety.

---
Source: The Go project, https://go.dev/doc/tutorial/json. Licence: BSD 3-Clause, text CC BY 4.0.
