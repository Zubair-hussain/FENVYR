# Introduction: Go toolchain selection

At startup, the `go` command selects which Go toolchain to use.
It consults the `GOTOOLCHAIN` setting,
which takes the form ``, `+auto`, or `+path`.
`GOTOOLCHAIN=auto` is shorthand for `GOTOOLCHAIN=local+auto`;
similarly, `GOTOOLCHAIN=path` is shorthand for `GOTOOLCHAIN=local+path`.
The `` sets the default Go toolchain:
`local` indicates the bundled Go toolchain
(the one that shipped with the `go` command being run), and otherwise `` must
be a specific Go toolchain name, such as `go1.21.0`.
The `go` command prefers to run the default Go toolchain.
As noted above, starting in Go 1.21, Go toolchains refuse to run in
workspaces or modules that require newer Go versions.
Instead, they report an error and exit.

When `GOTOOLCHAIN` is set to `local`, the `go` command always runs the bundled Go toolchain.

When `GOTOOLCHAIN` is set to `` (for example, `GOTOOLCHAIN=go1.21.0`),
the `go` command always runs that specific Go toolchain.
If a binary with that name is found in the system PATH, the `go` command uses it.
Otherwise the `go` command uses a Go toolchain it downloads and verifies.

When `GOTOOLCHAIN` is set to `+auto` or `+path` (or the shorthands `auto` or `path`),
the `go` command selects and runs a newer Go version as needed.
Specifically, it consults the `toolchain` and `go` lines in the current workspace's
`go.work` file or, when there is no workspace,
the main module's `go.mod` file.
If the `go.work` or `go.mod` file has a `toolchain ` line
and `` is newer than the default Go toolchain,
then the `go` command runs `` instead.
If the file has a `toolchain default` line,
then the `go` command runs the default Go toolchain,
disabling any attempt at updating beyond ``.
Otherwise, if the file has a `go ` line
and `` is newer than the default Go toolchain,
then the `go` command runs `go` instead.

To run a toolchain other than the bundled Go toolchain,
the `go` command searches the process's executable path
(`$PATH` on Unix and Plan 9, `%PATH%` on Windows)
for a program with the given name (for example, `go1.21.3`) and runs that program.
If no such program is found, the `go` command
[downloads and runs the specified Go toolchain](#download).
Using the `GOTOOLCHAIN` form `+path` disables the download fallback,
causing the `go` command to stop after searching the executable path.

Running `go version` prints the selected Go toolchain's version
(by running the selected toolchain's implementation of `go version`).

Running `GOTOOLCHAIN=local go version` prints the bundled Go toolchain's version.

Starting in Go 1.24, you can trace the `go` command's toolchain selection process
by adding `toolchaintrace=1` to the `GODEBUG` environment variable when you run the
`go` command.

---
Source: The Go project, https://go.dev/doc/toolchain. Licence: BSD 3-Clause, text CC BY 4.0.
