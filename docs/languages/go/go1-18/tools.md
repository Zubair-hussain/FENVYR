# Introduction to Go 1.18: Tools

### Fuzzing

Go 1.18 includes an implementation of fuzzing as described by
[the fuzzing proposal](/issue/44551).

See the [fuzzing landing page](/security/fuzz) to get
started.

Please be aware that fuzzing can consume a lot of memory and may impact your
machine’s performance while it runs. Also be aware that the fuzzing engine
writes values that expand test coverage to a fuzz cache directory within
`$GOCACHE/fuzz` while it runs. There is currently no limit to the
number of files or total bytes that may be written to the fuzz cache, so it
may occupy a large amount of storage (possibly several GBs).

### Go command

#### `go` `get`

`go` `get` no longer builds or installs packages in
module-aware mode. `go` `get` is now dedicated to
adjusting dependencies in `go.mod`. Effectively, the
`-d` flag is always enabled. To install the latest version
of an executable outside the context of the current module, use
[`go`
`install` `example.com/cmd@latest`](/ref/mod#go-install). Any
[version query](/ref/mod#version-queries)
may be used instead of `latest`. This form of `go`
`install` was added in Go 1.16, so projects supporting older
versions may need to provide install instructions for both `go`
`install` and `go` `get`. `go`
`get` now reports an error when used outside a module, since there
is no `go.mod` file to update. In GOPATH mode (with
`GO111MODULE=off`), `go` `get` still builds
and installs packages, as before.

#### Automatic `go.mod` and `go.sum` updates

The `go` `mod` `graph`,
`go` `mod` `vendor`,
`go` `mod` `verify`, and
`go` `mod` `why` subcommands
no longer automatically update the `go.mod` and
`go.sum` files.
(Those files can be updated explicitly using `go` `get`,
`go` `mod` `tidy`, or
`go` `mod` `download`.)

#### `go` `version`

The `go` command now embeds version control information in
binaries. It includes the currently checked-out revision, commit time, and a
flag indicating whether edited or untracked files are present. Version
control information is embedded if the `go` command is invoked in
a directory within a Git, Mercurial, Fossil, or Bazaar repository, and the
`main` package and its containing main module are in the same
repository. This information may be omitted using the flag
`-buildvcs=false`.

Additionally, the `go` command embeds information about the build,
including build and tool tags (set with `-tags`), compiler,
assembler, and linker flags (like `-gcflags`), whether cgo was
enabled, and if it was, the values of the cgo environment variables
(like `CGO_CFLAGS`).
Both VCS and build information may be read together with module
information using
`go` `version` `-m` `file` or
`runtime/debug.ReadBuildInfo` (for the currently running binary)
or the new [`debug/buildinfo`](#debug/buildinfo)
package.

The underlying data format of the embedded build information can change with
new go releases, so an older version of `go` may not handle the
build information produced with a newer version of `go`.
To read the version information from a binary built with `go` 1.18,
use the `go` `version` command and the
`debug/buildinfo` package from `go` 1.18+.

#### `go` `mod` `download`

If the main module's `go.mod` file
specifies [`go` `1.17`](/ref/mod#go-mod-file-go)
or higher, `go` `mod` `download` without
arguments now downloads source code for only the modules
explicitly [required](/ref/mod#go-mod-file-require) in the main
module's `go.mod` file. (In a `go` `1.17` or
higher module, that set already includes all dependencies needed to build the
packages and tests in the main module.)
To also download source code for transitive dependencies, use
`go` `mod` `download` `all`.

#### `go` `mod` `vendor`

The `go` `mod` `vendor` subcommand now
supports a `-o` flag to set the output directory.
(Other `go` commands still read from the `vendor`
directory at the module root when loading packages
with `-mod=vendor`, so the main use for this flag is for
third-party tools that need to collect package source code.)

#### `go` `mod` `tidy`

The `go` `mod` `tidy` command now retains
additional checksums in the `go.sum` file for modules whose source
code is needed to verify that each imported package is provided by only one
module in the [build list](/ref/mod#glos-build-list). Because this
condition is rare and failure to apply it results in a build error, this
change is _not_ conditioned on the `go` version in the main
module's `go.mod` file.

#### `go` `work`

The `go` command now supports a "Workspace" mode. If a
`go.work` file is found in the working directory or a
parent directory, or one is specified using the `GOWORK`
environment variable, it will put the `go` command into workspace mode.
In workspace mode, the `go.work` file will be used to
determine the set of main modules used as the roots for module
resolution, instead of using the normally-found `go.mod`
file to specify the single main module. For more information see the
[`go work`](/pkg/cmd/go#hdr-Workspace_maintenance)
documentation.

#### `go` `build` `-asan`

The `go` `build` command and related commands
now support an `-asan` flag that enables interoperation
with C (or C++) code compiled with the address sanitizer (C compiler
option `-fsanitize=address`).

#### `go` `test`

The `go` command now supports additional command line
options for the new [fuzzing support described
above](#fuzzing):

  - `go test` supports
    `-fuzz`, `-fuzztime`, and
    `-fuzzminimizetime` options.
    For documentation on these see
    [`go help testflag`](/pkg/cmd/go#hdr-Testing_flags).
  - `go clean` supports a `-fuzzcache`
    option.
    For documentation see
    [`go help clean`](/pkg/cmd/go#hdr-Remove_object_files_and_cached_files).

#### `//go:build` lines

Go 1.17 introduced `//go:build` lines as a more readable way to write build constraints,
instead of `//` `+build` lines.
As of Go 1.17, `gofmt` adds `//go:build` lines
to match existing `+build` lines and keeps them in sync,
while `go` `vet` diagnoses when they are out of sync.

Since the release of Go 1.18 marks the end of support for Go 1.16,
all supported versions of Go now understand `//go:build` lines.
In Go 1.18, `go` `fix` now removes the now-obsolete
`//` `+build` lines in modules declaring
`go` `1.18` or later in their `go.mod` files.

For more information, see [go.dev/design/draft-gobuild](/design/draft-gobuild).

### Gofmt

`gofmt` now reads and formats input files concurrently, with a
memory limit proportional to `GOMAXPROCS`. On a machine with
multiple CPUs, `gofmt` should now be significantly faster.

### Vet

#### Updates for Generics

The `vet` tool is updated to support generic code. In most cases,
it reports an error in generic code whenever it would report an error in the
equivalent non-generic code after substituting for type parameters with a
type from their
[type set](/ref/spec#Interface_types).
For example, `vet` reports a format error in

	func Print[T ~int|~string](t T) {
		fmt.Printf("%d", t)
	}

because it would report a format error in the non-generic equivalent of
`Print[string]`:

	func PrintString(x string) {
		fmt.Printf("%d", x)
	}

#### Precision improvements for existing checkers

The `cmd/vet` checkers `copylock`, `printf`,
`sortslice`, `testinggoroutine`, and `tests`
have all had moderate precision improvements to handle additional code patterns.
This may lead to newly reported errors in existing packages. For example, the
`printf` checker now tracks formatting strings created by
concatenating string constants. So `vet` will report an error in:

	  // fmt.Printf formatting directive %d is being passed to Println.
	  fmt.Println("%d"+` ≡ x (mod 2)`+"\n", x%2)

---
Source: The Go project, https://go.dev/doc/go1.18. Licence: BSD 3-Clause, text CC BY 4.0.
