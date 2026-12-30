# Tutorial: Working with JSON: Decoding

To decode JSON data we use the [`Unmarshal`](/pkg/encoding/json/v2#Unmarshal) function.

```
func Unmarshal(in []byte, out any, opts ...Options) (err error)
```

We must first create a place where the decoded data will be stored

```
var m Message
```

and call `json.Unmarshal`, passing it a `[]byte` of JSON data and a pointer to `m`

```
err := json.Unmarshal(b, &m)
```

If `b` contains valid JSON that fits in `m`,
after the call `err` will be `nil` and the data from `b` will have been
stored in the struct `m`,
as if by an assignment like:

```
m = Message{
	Name: "Alice",
	Body: "Hello",
	Time: time.Date(2011, 1, 25, 0, 0, 0, 0, time.UTC),
}
```

How does `Unmarshal` identify the fields in which to store the decoded data?
For a given JSON key `"Foo"`,
`Unmarshal` will look through the destination struct's fields to find (in
order of preference):

  - An exported field with a tag of `json:"Foo"` (see the [Go spec](/ref/spec#Struct_types)
    for more on struct tags), or

  - An exported field named `Foo`.

What happens when the structure of the JSON data doesn't exactly match the Go type?

```
b := []byte(`{"Name":"Bob","Food":"Pickle"}`)
var m Message
err := json.Unmarshal(b, &m)
```

`Unmarshal` will decode only the fields that it can find in the destination type.
In this case, only the `Name` field of `m` will be populated,
and the `Food` field will be ignored.
This behavior is particularly useful when you wish to pick only a few specific
fields out of a large JSON blob.
It also means that any unexported fields in the destination struct will
be unaffected by `Unmarshal`.

But what if you don't know the structure of your JSON data beforehand?

---
Source: The Go project, https://go.dev/doc/tutorial/json. Licence: BSD 3-Clause, text CC BY 4.0.
