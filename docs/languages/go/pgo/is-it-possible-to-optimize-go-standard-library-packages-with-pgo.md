# Profile-guided optimization: Is it possible to optimize Go standard library packages with PGO?

Yes.
PGO in Go applies to the entire program.
All packages are rebuilt to consider potential profile-guided optimizations, including standard library packages.

---
Source: The Go project, https://go.dev/doc/pgo. Licence: BSD 3-Clause, text CC BY 4.0.
