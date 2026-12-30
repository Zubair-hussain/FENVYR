# Profile-guided optimization: Will PGO with an unrepresentative profile make my program slower than no PGO?

It should not.
While a profile that is not representative of production behavior will result in optimizations in cold parts of the application, it should not make hot parts of the application slower.
If you encounter a program where PGO results in worse performance than disabling PGO, please file an issue at [go.dev/issue/new](/issue/new).

---
Source: The Go project, https://go.dev/doc/pgo. Licence: BSD 3-Clause, text CC BY 4.0.
