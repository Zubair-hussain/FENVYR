# Semicolons

The formal syntax uses semicolons `";"` as terminators in
a number of productions. Go programs may omit most of these semicolons
using the following two rules:

- When the input is broken into tokens, a semicolon is automatically inserted
into the token stream immediately after a line's final token if that token is

- an
	    identifier

- an
	    integer,
	    floating-point,
	    imaginary,
	    rune, or
	    string literal

- one of the keywords
	    `break`,
	    `continue`,
	    `fallthrough`, or
	    `return`

- one of the operators and punctuation
	    `++`,
	    `--`,
	    `)`,
	    `]`, or
	    `}`

- To allow complex statements to occupy a single line, a semicolon
may be omitted before a closing `")"` or `"}"`.

To reflect idiomatic use, code examples in this document elide semicolons
using these rules.

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
