# Introduction: Go toolchain names

The standard Go toolchains are named `goV` where *V* is a Go version
denoting a beta release, release candidate, or release.
For example, `go1.21rc1` and `go1.21.0` are toolchain names;
`go1.21` and `go1.22` are not (the initial releases are `go1.21.0` and `go1.22.0`),
but `go1.20` and `go1.19` are.

Non-standard toolchains use names of the form `goV-suffix`
for any suffix.

Toolchains are compared by comparing the version `V` embedded in the name
(dropping the initial `go` and discarding off any suffix beginning with `-`).
For example, `go1.21.0` and `go1.21.0-custom` compare equal for ordering purposes.

---
Source: The Go project, https://go.dev/doc/toolchain. Licence: BSD 3-Clause, text CC BY 4.0.
