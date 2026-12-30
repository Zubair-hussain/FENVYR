# Introduction to Go 1.19: Tools

### Doc Comments

Go 1.19 adds support for links, lists, and clearer headings in doc comments.
As part of this change, [`gofmt`](/cmd/gofmt)
now reformats doc comments to make their rendered meaning clearer.
See “[Go Doc Comments](/doc/comment)”
for syntax details and descriptions of common mistakes now highlighted by `gofmt`.
As another part of this change, the new package [go/doc/comment](/pkg/go/doc/comment/)
provides parsing and reformatting of doc comments
as well as support for rendering them to HTML, Markdown, and text.

### New `unix` build constraint

The build constraint `unix` is now recognized
in `//go:build` lines. The constraint is satisfied
if the target operating system, also known as `GOOS`, is
a Unix or Unix-like system. For the 1.19 release it is satisfied
if `GOOS` is one of
`aix`, `android`, `darwin`,
`dragonfly`, `freebsd`, `hurd`,
`illumos`, `ios`, `linux`,
`netbsd`, `openbsd`, or `solaris`.
In future releases the `unix` constraint may match
additional newly supported operating systems.

### Go command

The `-trimpath` flag, if set, is now included in the build settings
stamped into Go binaries by `go` `build`, and can be
examined using
[`go` `version` `-m`](https://pkg.go.dev/cmd/go#hdr-Print_Go_version)
or [`debug.ReadBuildInfo`](https://pkg.go.dev/runtime/debug#ReadBuildInfo).

`go` `generate` now sets the `GOROOT`
environment variable explicitly in the generator's environment, so that
generators can locate the correct `GOROOT` even if built
with `-trimpath`.

`go` `test` and `go` `generate` now place
`GOROOT/bin` at the beginning of the `PATH` used for the
subprocess, so tests and generators that execute the `go` command
will resolve it to same `GOROOT`.

`go` `env` now quotes entries that contain spaces in
the `CGO_CFLAGS`, `CGO_CPPFLAGS`, `CGO_CXXFLAGS`, `CGO_FFLAGS`, `CGO_LDFLAGS`,
and `GOGCCFLAGS` variables it reports.

`go` `list` `-json` now accepts a
comma-separated list of JSON fields to populate. If a list is specified,
the JSON output will include only those fields, and
`go` `list` may avoid work to compute fields that are
not included. In some cases, this may suppress errors that would otherwise
be reported.

The `go` command now caches information necessary to load some modules,
which should result in a speed-up of some `go` `list` invocations.

### Vet

The `vet` checker “errorsas” now reports when
[`errors.As`](/pkg/errors/#As) is called
with a second argument of type `*error`,
a common mistake.

---
Source: The Go project, https://go.dev/doc/go1.19. Licence: BSD 3-Clause, text CC BY 4.0.
