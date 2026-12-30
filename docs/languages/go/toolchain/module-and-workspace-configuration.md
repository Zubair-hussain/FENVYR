# Introduction: Module and workspace configuration

Go modules and workspaces specify version-related configuration
in their `go.mod` or `go.work` files.

The `go` line declares the minimum required Go version for using
the module or workspace.
For compatibility reasons, if the `go` line is omitted from a `go.mod` file,
the module is considered to have an implicit `go 1.16` line,
and if the `go` line is omitted from a `go.work` file,
the workspace is considered to have an implicit `go 1.18` line.

The `toolchain` line declares a suggested toolchain to use with
the module or workspace.
As described in “[Go toolchain selection](#select)” below,
the `go` command may run this specific toolchain when operating
in that module or workspace
if the default toolchain's version is less than the suggested toolchain's version.
If the `toolchain` line is omitted,
the module or workspace is considered to have an implicit
`toolchain goV` line,
where *V* is the Go version from the `go` line.

For example, a `go.mod` that says `go 1.21.0` with no `toolchain` line
is interpreted as if it had a `toolchain go1.21.0` line.

The Go toolchain refuses to load a module or workspace that declares
a minimum required Go version greater than the toolchain's own version.

For example, Go 1.21.2 will refuse to load a module or workspace
with a `go 1.21.3` or `go 1.22` line.

A module's `go` line must declare a version greater than or equal to
the `go` version declared by each of the modules listed in `require` statements.
A workspace's `go` line must declare a version greater than or equal to
the `go` version declared by each of the modules listed in `use` statements.

For example, if module *M* requires a dependency *D* with a `go.mod`
that declares `go 1.22.0`, then *M*'s `go.mod` cannot say `go 1.21.3`.

The `go` line for each module sets the language version the compiler
enforces when compiling packages in that module.
The language version can be changed on a per-file basis by using a
[build constraint](/cmd/go#hdr-Build_constraints):
if a build constraint is present and implies a minimum version of at least `go1.21`,
the language version used when compiling that file will be that minimum version.

For example, a module containing code that uses the Go 1.21 language version
should have a `go.mod` file with a `go` line such as `go 1.21` or `go 1.21.3`.
If a specific source file should be compiled only when using a newer Go toolchain,
adding `//go:build go1.22` to that source file both ensures that only Go 1.22 and
newer toolchains will compile the file and also changes the language version in that
file to Go 1.22.

The `go` and `toolchain` lines are most conveniently and safely modified
by using `go get`; see the [section dedicated to `go get` below](#get).

Before Go 1.21, Go toolchains treated the `go` line as an advisory requirement:
if builds succeeded the toolchain assumed everything worked,
and if not it printed a note about the potential version mismatch.
Go 1.21 changed the `go` line to be a mandatory requirement instead.
This behavior is partly backported to earlier language versions:
Go 1.19 releases starting at Go 1.19.13 and Go 1.20 releases starting at Go 1.20.8,
refuse to load workspaces or modules declaring version Go 1.22 or later.

Before Go 1.21, toolchains did not require a module
or workspace to have a `go` line greater than or equal to the
`go` version required by each of its dependency modules.

---
Source: The Go project, https://go.dev/doc/toolchain. Licence: BSD 3-Clause, text CC BY 4.0.
