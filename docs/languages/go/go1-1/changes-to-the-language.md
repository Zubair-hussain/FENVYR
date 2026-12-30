# Introduction to Go 1.1: Changes to the language

[The Go compatibility document](/doc/go1compat.html) promises
that programs written to the Go 1 language specification will continue to operate,
and those promises are maintained.
In the interest of firming up the specification, though, there are
details about some error cases that have been clarified.
There are also some new language features.

### Integer division by zero

In Go 1, integer division by a constant zero produced a run-time panic:

	func f(x int) int {
		return x/0
	}

In Go 1.1, an integer division by constant zero is not a legal program, so it is a compile-time error.

### Surrogates in Unicode literals

The definition of string and rune literals has been refined to exclude surrogate halves from the
set of valid Unicode code points.
See the [Unicode](#unicode) section for more information.

### Method values

Go 1.1 now implements
[method values](/ref/spec#Method_values),
which are functions that have been bound to a specific receiver value.
For instance, given a
[`Writer`](/pkg/bufio/#Writer)
value `w`,
the expression
`w.Write`,
a method value, is a function that will always write to `w`; it is equivalent to
a function literal closing over `w`:

	func (p []byte) (n int, err error) {
		return w.Write(p)
	}

Method values are distinct from method expressions, which generate functions
from methods of a given type; the method expression `(*bufio.Writer).Write`
is equivalent to a function with an extra first argument, a receiver of type
`(*bufio.Writer)`:

	func (w *bufio.Writer, p []byte) (n int, err error) {
		return w.Write(p)
	}

_Updating_: No existing code is affected; the change is strictly backward-compatible.

### Return requirements

Before Go 1.1, a function that returned a value needed an explicit "return"
or call to `panic` at
the end of the function; this was a simple way to make the programmer
be explicit about the meaning of the function. But there are many cases
where a final "return" is clearly unnecessary, such as a function with
only an infinite "for" loop.

In Go 1.1, the rule about final "return" statements is more permissive.
It introduces the concept of a
[_terminating statement_](/ref/spec#Terminating_statements),
a statement that is guaranteed to be the last one a function executes.
Examples include
"for" loops with no condition and "if-else"
statements in which each half ends in a "return".
If the final statement of a function can be shown _syntactically_ to
be a terminating statement, no final "return" statement is needed.

Note that the rule is purely syntactic: it pays no attention to the values in the
code and therefore requires no complex analysis.

_Updating_: The change is backward-compatible, but existing code
with superfluous "return" statements and calls to `panic` may
be simplified manually.
Such code can be identified by `go vet`.

---
Source: The Go project, https://go.dev/doc/go1.1. Licence: BSD 3-Clause, text CC BY 4.0.
