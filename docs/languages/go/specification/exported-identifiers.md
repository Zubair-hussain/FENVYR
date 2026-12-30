# Exported identifiers

An identifier may be exported to permit access to it from another package.
An identifier is exported if both:

- the first character of the identifier's name is a Unicode uppercase
	letter (Unicode character category Lu); and

- the identifier is declared in the package block
	or it is a field name or
	method name.

All other identifiers are not exported.

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
