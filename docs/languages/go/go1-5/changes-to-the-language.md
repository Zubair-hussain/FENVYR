# Introduction to Go 1.5: Changes to the language

### Map literals

Due to an oversight, the rule that allowed the element type to be elided from slice literals was not
applied to map keys.
This has been [corrected](/cl/2591) in Go 1.5.
An example will make this clear.
As of Go 1.5, this map literal,

	m := map[Point]string{
	    Point{29.935523, 52.891566}:   "Persepolis",
	    Point{-25.352594, 131.034361}: "Uluru",
	    Point{37.422455, -122.084306}: "Googleplex",
	}

may be written as follows, without the `Point` type listed explicitly:

	m := map[Point]string{
	    {29.935523, 52.891566}:   "Persepolis",
	    {-25.352594, 131.034361}: "Uluru",
	    {37.422455, -122.084306}: "Googleplex",
	}

---
Source: The Go project, https://go.dev/doc/go1.5. Licence: BSD 3-Clause, text CC BY 4.0.
