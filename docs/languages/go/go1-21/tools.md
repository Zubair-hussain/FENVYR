# Introduction to Go 1.21: Tools

Go 1.21 adds improved support for backwards compatibility and forwards compatibility
in the Go toolchain.

To improve backwards compatibility, Go 1.21 formalizes
Go's use of the GODEBUG environment variable to control
the default behavior for changes that are non-breaking according to the
[compatibility policy](/doc/go1compat)
but nonetheless may cause existing programs to break.
(For example, programs that depend on buggy behavior may break
when a bug is fixed, but bug fixes are not considered breaking changes.)
When Go must make this kind of behavior change,
it now chooses between the old and new behavior based on the
`go` line in the workspace's `go.work` file
or else the main module's `go.mod` file.
Upgrading to a new Go toolchain but leaving the `go` line
set to its original (older) Go version preserves the behavior of the older
toolchain.
With this compatibility support, the latest Go toolchain should always
be the best, most secure, implementation of an older version of Go.
See “[Go, Backwards Compatibility, and GODEBUG](/doc/godebug)” for details.

To improve forwards compatibility, Go 1.21 now reads the `go` line
in a `go.work` or `go.mod` file as a strict
minimum requirement: `go` `1.21.0` means
that the workspace or module cannot be used with Go 1.20 or with Go 1.21rc1.
This allows projects that depend on fixes made in later versions of Go
to ensure that they are not used with earlier versions.
It also gives better error reporting for projects that make use of new Go features:
when the problem is that a newer Go version is needed,
that problem is reported clearly, instead of attempting to build the code
and printing errors about unresolved imports or syntax errors.

To make these new stricter version requirements easier to manage,
the `go` command can now invoke not just the toolchain
bundled in its own release but also other Go toolchain versions found in the PATH
or downloaded on demand.
If a `go.mod` or `go.work` `go` line
declares a minimum requirement on a newer version of Go, the `go`
command will find and run that version automatically.
The new `toolchain` directive sets a suggested minimum toolchain to use,
which may be newer than the strict `go` minimum.
See “[Go Toolchains](/doc/toolchain)” for details.

### Go command

The `-pgo` build flag now defaults to `-pgo=auto`,
and the restriction of specifying a single main package on the command
line is now removed. If a file named `default.pgo` is present
in the main package's directory, the `go` command will use
it to enable profile-guided optimization for building the corresponding
program.

The `-C` `dir` flag must now be the first
flag on the command-line when used.

The new `go` `test` option
`-fullpath` prints full path names in test log messages,
rather than just base names.

The `go` `test` `-c` flag now
supports writing test binaries for multiple packages, each to
`pkg.test` where `pkg` is the package name.
It is an error if more than one test package being compiled has a given package name.

The `go` `test` `-o` flag now
accepts a directory argument, in which case test binaries are written to that
directory instead of the current directory.

When using an external (C) linker with cgo enabled, the `runtime/cgo` package is
now supplied to the Go linker as an additional dependency to ensure that the Go
runtime is compatible with any additional libraries added by the C linker.

### Cgo

In files that `import "C"`, the Go toolchain now
correctly reports errors for attempts to declare Go methods on C types.

---
Source: The Go project, https://go.dev/doc/go1.21. Licence: BSD 3-Clause, text CC BY 4.0.
