# Introduction to Go 1.9: Changes to the language

There are two changes to the language.

Go now supports type aliases to support gradual code repair while
moving a type between packages.
The [type alias
design document](/design/18130-type-alias)
and [an
article on refactoring](/talks/2016/refactor.article) cover the problem in detail.
In short, a type alias declaration has the form:

	type T1 = T2

This declaration introduces an alias name `T1`—an
alternate spelling—for the type denoted by `T2`; that is,
both `T1` and `T2` denote the same type.

A smaller language change is that the
[language specification
now states](/ref/spec#Floating_point_operators) when implementations are allowed to fuse floating
point operations together, such as by using an architecture's "fused
multiply and add" (FMA) instruction to compute `x*y` `+` `z`
without rounding the intermediate result `x*y`.
To force the intermediate rounding, write `float64(x*y)` `+` `z`.

---
Source: The Go project, https://go.dev/doc/go1.9. Licence: BSD 3-Clause, text CC BY 4.0.
