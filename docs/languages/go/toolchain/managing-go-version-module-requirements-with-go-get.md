# Introduction: Managing Go version module requirements with go get

In general the `go` command treats the `go` and `toolchain` lines
as declaring versioned toolchain dependencies of the main module.
The `go get` command can manage these lines just as it manages
the `require` lines that specify versioned module dependencies.

For example, `go get go@1.22.1 toolchain@1.24rc1` changes the main module's
`go.mod` file to read `go 1.22.1` and `toolchain go1.24rc1`.

The `go` command understands that the `go` dependency requires a `toolchain` dependency
with a greater or equal Go version.

Continuing the example, a later `go get go@1.25.0` will update
the toolchain to `go1.25.0` as well.
When the toolchain matches the `go` line exactly, it can be
omitted and implied, so this `go get` will delete the `toolchain` line.

The same requirement applies in reverse when downgrading:
if the `go.mod` starts at `go 1.22.1` and `toolchain go1.24rc1`,
then `go get toolchain@go1.22.9` will update only the `toolchain` line,
but `go get toolchain@go1.21.3` will downgrade the `go` line to
`go 1.21.3` as well.
The effect will be to leave just `go 1.21.3` with no `toolchain` line.

The special form `toolchain@none` means to remove any `toolchain` line,
as in `go get toolchain@none` or `go get go@1.25.0 toolchain@none`.

The `go` command understands the version syntax for
`go` and `toolchain` dependencies as well as queries.

For example, just as `go get example.com/widget@v1.2` uses
the latest `v1.2` version of `example.com/widget` (perhaps `v1.2.3`),
`go get go@1.22` uses the latest available release of the Go 1.22 language version
(perhaps `1.22rc3`, or perhaps `1.22.3`).
The same applies to `go get toolchain@go1.22`.

The `go get` and `go mod tidy` commands maintain the `go` line to
be greater than or equal to the `go` line of any required dependency module.

For example, if the main module has `go 1.22.1` and we run
`go get example.com/widget@v1.2.3` which declares `go 1.24rc1`,
then `go get` will update the main module's `go` line to `go 1.24rc1`.

Continuing the example, a later `go get go@1.22.1` will
downgrade `example.com/widget` to a version compatible with Go 1.22.1
or else remove the requirement entirely,
just as it would when downgrading any other dependency of `example.com/widget`.

Before Go 1.21, the suggested way to update a module to a new Go version (say, Go 1.22)
was `go mod tidy -go=1.22`, to make sure that any adjustments
specific to Go 1.22 were made to the `go.mod` at the same time that the
`go` line is updated.
That form is still valid, but the simpler `go get go@1.22` is now preferred.

When `go get` is run in a module in a directory contained in a workspace root,
`go get` mostly ignores the workspace,
but it does update the `go.work` file to upgrade the `go` line
when the workspace would otherwise be left with too old a `go` line.

---
Source: The Go project, https://go.dev/doc/toolchain. Licence: BSD 3-Clause, text CC BY 4.0.
