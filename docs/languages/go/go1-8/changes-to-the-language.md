# Introduction to Go 1.8: Changes to the language

When explicitly converting a value from one struct type to another,
as of Go 1.8 the tags are ignored. Thus two structs that differ
only in their tags may be converted from one to the other:

	func example() {
		type T1 struct {
			X int `json:"foo"`
		}
		type T2 struct {
			X int `json:"bar"`
		}
		var v1 T1
		var v2 T2
		v1 = T1(v2) // now legal
	}

The language specification now only requires that implementations
support up to 16-bit exponents in floating-point constants. This does not affect
either the “[`gc`](/cmd/compile/)” or
`gccgo` compilers, both of
which still support 32-bit exponents.

---
Source: The Go project, https://go.dev/doc/go1.8. Licence: BSD 3-Clause, text CC BY 4.0.
