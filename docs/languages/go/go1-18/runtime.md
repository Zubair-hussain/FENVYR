# Introduction to Go 1.18: Runtime

The garbage collector now includes non-heap sources of garbage collector work
(e.g., stack scanning) when determining how frequently to run. As a result,
garbage collector overhead is more predictable when these sources are
significant. For most applications these changes will be negligible; however,
some Go applications may now use less memory and spend more time on garbage
collection, or vice versa, than before. The intended workaround is to tweak
`GOGC` where necessary.

The runtime now returns memory to the operating system more efficiently and has
been tuned to work more aggressively as a result.

Go 1.17 generally improved the formatting of arguments in stack traces,
but could print inaccurate values for arguments passed in registers.
This is improved in Go 1.18 by printing a question mark (`?`)
after each value that may be inaccurate.

The built-in function `append` now uses a slightly different formula
when deciding how much to grow a slice when it must allocate a new underlying array.
The new formula is less prone to sudden transitions in allocation behavior.

---
Source: The Go project, https://go.dev/doc/go1.18. Licence: BSD 3-Clause, text CC BY 4.0.
