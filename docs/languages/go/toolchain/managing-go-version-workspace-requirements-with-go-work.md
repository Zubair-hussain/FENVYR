# Introduction: Managing Go version workspace requirements with go work

As noted in the previous section, `go get` run in a directory
inside a workspace root will take care to update the `go.work` file's `go` line
as needed to be greater than or equal to any module inside that root.
However, workspaces can also refer to modules outside the root directory;
running `go get` in those directories may result in an invalid workspace
configuration, one in which the `go` version declared in `go.work` is less
than one or more of the modules in the `use` directives.

The command `go work use`, which adds new `use` directives, also checks
that the `go` version in the `go.work` file is new enough for all the
existing `use` directives.
To update a workspace that has gotten its `go` version out of sync
with its modules, run `go work use` with no arguments.

The commands `go work init` and `go work sync` also update the `go`
version as needed.

To remove the `toolchain` line from a `go.work` file, use
`go work edit -toolchain=none`.

---
Source: The Go project, https://go.dev/doc/toolchain. Licence: BSD 3-Clause, text CC BY 4.0.
