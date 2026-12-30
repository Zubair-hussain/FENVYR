# Introduction to Go 1.10: Changes to the language

There are no significant changes to the language specification.

A corner case involving shifts of untyped constants has been clarified,
and as a result the compilers have been updated to allow the index expression
`x[1.0` `<<` `s]` where `s` is an unsigned integer;
the [go/types](/pkg/go/types/) package already did.

The grammar for method expressions has been updated to relax the
syntax to allow any type expression as a receiver;
this matches what the compilers were already implementing.
For example, `struct{io.Reader}.Read` is a valid, if unusual,
method expression that the compilers already accepted and is
now permitted by the language grammar.

---
Source: The Go project, https://go.dev/doc/go1.10. Licence: BSD 3-Clause, text CC BY 4.0.
