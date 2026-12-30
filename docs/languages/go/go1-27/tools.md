# Introduction to Go 1.27: Tools

Response file (`@file`) parsing is now supported for the `compile`, `link`, `asm`, `cgo`, `cover`, and `pack` tools.
The response file contains whitespace-separated arguments with support for single-quoted and double-quoted strings, escape sequences, and backslash-newline line continuation.
The format is compatible with GCC's response file implementation to ensure interoperability with existing build systems.

### Go command

The `go` command no longer has support for the `bzr` version control system.
It will no longer be able to directly fetch modules hosted on `bzr` servers.

#### `GODEBUG`

Starting with Go 1.27, the `go` command now recognizes a `GODEBUG` setting
for which support was removed (such as `asynctimerchan`, see [below](#runtime)) if it appears in `go.mod`
files (`godebug` entries) and `.go` source files (`//go:debug` comments).
It accepts these settings if they are set to the final default value established before
the setting was removed.
If they are set to an old value, the `go` command will fail.
This change is in the spirit of the [Go 1 compatibility guarantee](/doc/go1compat)
and allows existing programs that set supported `GODEBUG` settings to continue to
build and run without changes even when the respective setting support has been removed.

#### `go test`

`go test` now invokes the `stdversion` vet check by default.
This reports the use of standard library symbols that are too new
for the Go version in force in the referring file,
as determined by `go` directive in `go.mod` and build tags on the file.

`go test -json` now annotates `"Action":"output"` lines with an optional
new field `"OutputType"`, specifying the type of output.
Currently, the possible values include "error", "error-continue", and "frame".
See [cmd/test2json help](/cmd/test2json#hdr-Output_Format) for details.

#### `go doc`

The `go doc` command now supports `package@version` syntax, such as
`go doc example.com/pkg@v1.2.3`.

The `go doc` command now accepts the `-ex` command-line option to
list executable examples of the given package or symbol.
When an example name is passed on the command line (such as
`go doc bytes.ExampleBuffer`), `go doc` now prints the example source
code along with comments.

#### `go fix`

The `go fix` command contains several new modernizers (`atomictypes`, `embedlit`, `slicesbackward`, and `unsafefuncs`).

The existing `fmtappendf` analyzer was removed due to stylistic concerns.

The existing `waitgroup` analyzer was renamed to `waitgroupgo` to avoid ambiguity.

#### `go mod tidy`

For modules specifying `go 1.27` or later in their `go.mod` file, `go mod tidy`
now automatically merges duplicate require blocks. This ensures the file
maintains a clean, standard structure containing at most two require blocks:
one for direct dependencies and one for indirect dependencies.

Existing comment blocks attached to dependencies are preserved during this
consolidation. If a comment block is associated with a mixed set of directives
(containing both direct and indirect dependencies), the comment block is merged
and attached to the new direct dependency block.

Previously, if a `go.mod` file accumulated multiple disjoint require blocks
(often due to manual edits, unresolved Git merge conflicts, or legacy upgrades)
`go mod tidy` would leave the extra blocks intact or inadvertently create new
ones. The tool now strictly enforces the two-block layout, consolidating
disparate requirements into their respective blocks and cleaning up the
structure of the module file automatically.

### Gofmt

This release includes a fix to the logic used by `gofmt` (and
[`go/format`](/pkg/go/format)) in deciding column alignment. The
previous logic caused the behavior of `gofmt` to vary slightly across
CPU architectures. The new logic changes the alignment decision for a
small number of files, so running `gofmt` from Go 1.27 on previously
formatted code may produce minor whitespace changes.

### Vet

The [printf](https://pkg.go.dev/golang.org/x/tools/go/analysis/passes/printf)
analyzer now reports calls such as `fmt.Errorf("...: %w", p)` in which
the `%w` operand `p` has type `*E`, where the type `E` itself
implements `error`. Wrapping a pointer in this way is usually a latent bug
since it causes spurious failures of operations that test for
a particular error type, such as a type assertion or call to
[`errors.Is`](/pkg/errors#Is).

### Trace

`go tool trace`'s `-http` command-line option now restricts the listen
address to localhost when passed only a port (e.g., `-http=:6060`).
This change makes `go tool trace` consistent with the behavior of
`go tool pprof`'s `-http` flag.
To listen on all addresses, explicitly include the specified address
(e.g., `-http=0.0.0.0:6060`).

---
Source: The Go project, https://go.dev/doc/go1.27. Licence: BSD 3-Clause, text CC BY 4.0.
