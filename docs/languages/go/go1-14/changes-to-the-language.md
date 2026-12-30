# Introduction to Go 1.14: Changes to the language

Per the [overlapping interfaces proposal](https://github.com/golang/proposal/blob/master/design/6977-overlapping-interfaces.md),
Go 1.14 now permits embedding of interfaces with overlapping method sets:
methods from an embedded interface may have the same names and identical signatures
as methods already present in the (embedding) interface. This solves problems that typically
(but not exclusively) occur with diamond-shaped embedding graphs.
Explicitly declared methods in an interface must remain
[unique](https://tip.golang.org/ref/spec#Uniqueness_of_identifiers), as before.

---
Source: The Go project, https://go.dev/doc/go1.14. Licence: BSD 3-Clause, text CC BY 4.0.
