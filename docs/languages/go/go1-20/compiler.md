# Introduction to Go 1.20: Compiler

Go 1.20 adds preview support for profile-guided optimization (PGO).
PGO enables the toolchain to perform application- and workload-specific
optimizations based on run-time profile information.
Currently, the compiler supports pprof CPU profiles, which can be collected
through usual means, such as the `runtime/pprof` or
`net/http/pprof` packages.
To enable PGO, pass the path of a pprof profile file via the
`-pgo` flag to `go` `build`,
as mentioned [above](#go-command).
Go 1.20 uses PGO to more aggressively inline functions at hot call sites.
Benchmarks for a representative set of Go programs show enabling
profile-guided inlining optimization improves performance about 3–4%.
See the [PGO user guide](/doc/pgo) for detailed documentation.
We plan to add more profile-guided optimizations in future releases.
Note that profile-guided optimization is a preview, so please use it
with appropriate caution.

The Go 1.20 compiler upgraded its front-end to use a new way of handling the
compiler's internal data, which fixes several generic-types issues and enables
type declarations within generic functions and methods.

The compiler now [rejects anonymous interface cycles](/issue/56103)
with a compiler error by default.
These arise from tricky uses of [embedded interfaces](/ref/spec#Embedded_interfaces)
and have always had subtle correctness issues,
yet we have no evidence that they're actually used in practice.
Assuming no reports from users adversely affected by this change,
we plan to update the language specification for Go 1.22 to formally disallow them
so tools authors can stop supporting them too.

Go 1.18 and 1.19 saw regressions in build speed, largely due to the addition
of support for generics and follow-on work. Go 1.20 improves build speeds by
up to 10%, bringing it back in line with Go 1.17.
Relative to Go 1.19, generated code performance is also generally slightly improved.

---
Source: The Go project, https://go.dev/doc/go1.20. Licence: BSD 3-Clause, text CC BY 4.0.
