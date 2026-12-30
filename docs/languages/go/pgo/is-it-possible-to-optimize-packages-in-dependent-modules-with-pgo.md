# Profile-guided optimization: Is it possible to optimize packages in dependent modules with PGO?

Yes.
PGO in Go applies to the entire program.
All packages are rebuilt to consider potential profile-guided optimizations, including packages in dependencies.
This means that the unique way your application uses a dependency impacts the optimizations applied to that dependency.

---
Source: The Go project, https://go.dev/doc/pgo. Licence: BSD 3-Clause, text CC BY 4.0.
