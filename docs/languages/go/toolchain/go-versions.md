# Introduction: Go versions

Released versions of Go use the version syntax ‘1.*N*.*P*’, denoting the *P*th release of Go 1.*N*.
The initial release is 1.*N*.0, like in ‘1.21.0’. Later releases like 1.*N*.9 are often referred to as patch releases.

Go 1.*N* release candidates, which are issued before 1.*N*.0, use the version syntax ‘1.*N*rc*R*’.
The first release candidate for Go 1.*N* has version 1.*N*rc1, like in `1.23rc1`.

The syntax ‘1.*N*’ is called a “language version”. It denotes the overall family of Go releases
implementing that version of the Go language and standard library.

The language version for a Go version is the result of truncating everything after the *N*:
1.21, 1.21rc2, and 1.21.3 all implement language version 1.21.

Released Go toolchains such as Go 1.21.0 and Go 1.21rc1 report that specific version
(for example, `go1.21.0` or `go1.21rc1`)
from `go version` and [`runtime.Version`](/pkg/runtime/#Version).
Unreleased (still in development) Go toolchains built from the Go development repository
instead report only the language version (for example, `go1.21`).

Any two Go versions can be compared to decide whether one is less than, greater than,
or equal to the other. If the language versions are different, that decides the comparison:
1.21.9 < 1.22. Within a language version, the ordering from least to greatest is:
the language version itself, then release candidates ordered by *R*, then releases ordered by *P*.

For example, 1.21 < 1.21rc1 < 1.21rc2 < 1.21.0 < 1.21.1 < 1.21.2.

Before Go 1.21, the initial release of a Go toolchain was version 1.*N*, not 1.*N*.0,
so for *N* < 21, the ordering is adjusted to place 1.*N* after the release candidates.

For example, 1.20rc1 < 1.20rc2 < 1.20rc3 < 1.20 < 1.20.1.

Earlier versions of Go had beta releases, with versions like 1.18beta2.
Beta releases are placed immediately before release candidates in the version ordering.

For example, 1.18beta1 < 1.18beta2 < 1.18rc1 < 1.18 < 1.18.1.

---
Source: The Go project, https://go.dev/doc/toolchain. Licence: BSD 3-Clause, text CC BY 4.0.
