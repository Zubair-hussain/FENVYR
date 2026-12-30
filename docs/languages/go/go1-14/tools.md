# Introduction to Go 1.14: Tools

### Go command

#### Vendoring

When the main module contains a top-level `vendor` directory and
its `go.mod` file specifies `go` `1.14` or
higher, the `go` command now defaults to `-mod=vendor`
for operations that accept that flag. A new value for that flag,
`-mod=mod`, causes the `go` command to instead load
modules from the module cache (as when no `vendor` directory is
present).

When `-mod=vendor` is set (explicitly or by default), the
`go` command now verifies that the main module's
`vendor/modules.txt` file is consistent with its
`go.mod` file.

`go` `list` `-m` no longer silently omits
transitive dependencies that do not provide packages in
the `vendor` directory. It now fails explicitly if
`-mod=vendor` is set and information is requested for a module not
mentioned in `vendor/modules.txt`.

#### Flags

The `go` `get` command no longer accepts
the `-mod` flag. Previously, the flag's setting either
[was ignored](/issue/30345) or
[caused the build to fail](/issue/32502).

`-mod=readonly` is now set by default when the `go.mod`
file is read-only and no top-level `vendor` directory is present.

`-modcacherw` is a new flag that instructs the `go`
command to leave newly-created directories in the module cache at their
default permissions rather than making them read-only.
The use of this flag makes it more likely that tests or other tools will
accidentally add files not included in the module's verified checksum.
However, it allows the use of `rm` `-rf`
(instead of `go` `clean` `-modcache`)
to remove the module cache.

`-modfile=file` is a new flag that instructs the `go`
command to read (and possibly write) an alternate `go.mod` file
instead of the one in the module root directory. A file
named `go.mod` must still be present in order to determine the
module root directory, but it is not accessed. When `-modfile` is
specified, an alternate `go.sum` file is also used: its path is
derived from the `-modfile` flag by trimming the `.mod`
extension and appending `.sum`.

#### Environment variables

`GOINSECURE` is a new environment variable that instructs
the `go` command to not require an HTTPS connection, and to skip
certificate validation, when fetching certain modules directly from their
origins. Like the existing `GOPRIVATE` variable, the value
of `GOINSECURE` is a comma-separated list of glob patterns.

#### Commands outside modules

When module-aware mode is enabled explicitly (by setting
`GO111MODULE=on`), most module commands have more
limited functionality if no `go.mod` file is present. For
example, `go` `build`,
`go` `run`, and other build commands can only build
packages in the standard library and packages specified as `.go`
files on the command line.

Previously, the `go` command would resolve each package path
to the latest version of a module but would not record the module path
or version. This resulted in [slow,
non-reproducible builds](/issue/32027).

`go` `get` continues to work as before, as do
`go` `mod` `download` and
`go` `list` `-m` with explicit versions.

#### `+incompatible` versions

If the latest version of a module contains a `go.mod` file,
`go` `get` will no longer upgrade to an
[incompatible](/cmd/go/#hdr-Module_compatibility_and_semantic_versioning)
major version of that module unless such a version is requested explicitly
or is already required.
`go` `list` also omits incompatible major versions
for such a module when fetching directly from version control, but may
include them if reported by a proxy.

#### `go.mod` file maintenance

`go` commands other than
`go` `mod` `tidy` no longer
remove a `require` directive that specifies a version of an indirect dependency
that is already implied by other (transitive) dependencies of the main
module.

`go` commands other than
`go` `mod` `tidy` no longer
edit the `go.mod` file if the changes are only cosmetic.

When `-mod=readonly` is set, `go` commands will no
longer fail due to a missing `go` directive or an erroneous
`// indirect` comment.

#### Module downloading

The `go` command now supports Subversion repositories in module mode.

The `go` command now includes snippets of plain-text error messages
from module proxies and other HTTP servers.
An error message will only be shown if it is valid UTF-8 and consists of only
graphic characters and spaces.

#### Testing

`go test -v` now streams `t.Log` output as it happens,
rather than at the end of all tests.

---
Source: The Go project, https://go.dev/doc/go1.14. Licence: BSD 3-Clause, text CC BY 4.0.
