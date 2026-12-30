# Introduction to Go 1.17: Tools

### Go command

#### Pruned module graphs in `go 1.17` modules

If a module specifies `go` `1.17` or higher, the module
graph includes only the _immediate_ dependencies of
other `go` `1.17` modules, not their full transitive
dependencies. (See [Module graph pruning](/ref/mod#graph-pruning)
for more detail.)

For the `go` command to correctly resolve transitive imports using
the pruned module graph, the `go.mod` file for each module needs to
include more detail about the transitive dependencies relevant to that module.
If a module specifies `go` `1.17` or higher in its
`go.mod` file, its `go.mod` file now contains an
explicit [`require`
directive](/ref/mod#go-mod-file-require) for every module that provides a transitively-imported package.
(In previous versions, the `go.mod` file typically only included
explicit requirements for _directly_-imported packages.)

Since the expanded `go.mod` file needed for module graph pruning
includes all of the dependencies needed to load the imports of any package in
the main module, if the main module specifies
`go` `1.17` or higher the `go` tool no longer
reads (or even downloads) `go.mod` files for dependencies if they
are not needed in order to complete the requested command.
(See [Lazy loading](/ref/mod#lazy-loading).)

Because the number of explicit requirements may be substantially larger in an
expanded Go 1.17 `go.mod` file, the newly-added requirements
on _indirect_ dependencies in a `go` `1.17`
module are maintained in a separate `require` block from the block
containing direct dependencies.

To facilitate the upgrade to Go 1.17 pruned module graphs, the
[`go` `mod` `tidy`](/ref/mod#go-mod-tidy)
subcommand now supports a `-go` flag to set or change
the `go` version in the `go.mod` file. To convert
the `go.mod` file for an existing module to Go 1.17 without
changing the selected versions of its dependencies, run:

	  go mod tidy -go=1.17

By default, `go` `mod` `tidy` verifies that
the selected versions of dependencies relevant to the main module are the same
versions that would be used by the prior Go release (Go 1.16 for a module that
specifies `go` `1.17`), and preserves
the `go.sum` entries needed by that release even for dependencies
that are not normally needed by other commands.

The `-compat` flag allows that version to be overridden to support
older (or only newer) versions, up to the version specified by
the `go` directive in the `go.mod` file. To tidy
a `go` `1.17` module for Go 1.17 only, without saving
checksums for (or checking for consistency with) Go 1.16:

	  go mod tidy -compat=1.17

Note that even if the main module is tidied with `-compat=1.17`,
users who `require` the module from a
`go` `1.16` or earlier module will still be able to
use it, provided that the packages use only compatible language and library
features.

The [`go` `mod` `graph`](/ref/mod#go-mod-graph)
subcommand also supports the `-go` flag, which causes it to report
the graph as seen by the indicated Go version, showing dependencies that may
otherwise be pruned out.

#### Module deprecation comments

Module authors may deprecate a module by adding a
[`// Deprecated:`
comment](/ref/mod#go-mod-file-module-deprecation) to `go.mod`, then tagging a new version.
`go` `get` now prints a warning if a module needed to
build packages named on the command line is deprecated. `go`
`list` `-m` `-u` prints deprecations for all
dependencies (use `-f` or `-json` to show the full
message). The `go` command considers different major versions to
be distinct modules, so this mechanism may be used, for example, to provide
users with migration instructions for a new major version.

#### `go` `get`

The `go` `get` `-insecure` flag is
deprecated and has been removed. To permit the use of insecure schemes
when fetching dependencies, please use the `GOINSECURE`
environment variable. The `-insecure` flag also bypassed module
sum validation, use `GOPRIVATE` or `GONOSUMDB` if
you need that functionality. See `go` `help`
`environment` for details.

`go` `get` prints a deprecation warning when installing
commands outside the main module (without the `-d` flag).
`go` `install` `cmd@version` should be used
instead to install a command at a specific version, using a suffix like
`@latest` or `@v1.2.3`. In Go 1.18, the `-d`
flag will always be enabled, and `go` `get` will only
be used to change dependencies in `go.mod`.

#### `go.mod` files missing `go` directives

If the main module's `go.mod` file does not contain
a [`go` directive](/doc/modules/gomod-ref#go) and
the `go` command cannot update the `go.mod` file, the
`go` command now assumes `go 1.11` instead of the
current release. (`go` `mod` `init` has added
`go` directives automatically [since
Go 1.12](/doc/go1.12#modules).)

If a module dependency lacks an explicit `go.mod` file, or
its `go.mod` file does not contain
a [`go` directive](/doc/modules/gomod-ref#go),
the `go` command now assumes `go 1.16` for that
dependency instead of the current release. (Dependencies developed in GOPATH
mode may lack a `go.mod` file, and
the `vendor/modules.txt` has to date never recorded
the `go` versions indicated by dependencies' `go.mod`
files.)

#### `vendor` contents

If the main module specifies `go` `1.17` or higher,
[`go` `mod` `vendor`](/ref/mod#go-mod-vendor)
now annotates
`vendor/modules.txt` with the `go` version indicated by
each vendored module in its own `go.mod` file. The annotated
version is used when building the module's packages from vendored source code.

If the main module specifies `go` `1.17` or higher,
`go` `mod` `vendor` now omits `go.mod`
and `go.sum` files for vendored dependencies, which can otherwise
interfere with the ability of the `go` command to identify the correct
module root when invoked within the `vendor` tree.

#### Password prompts

The `go` command by default now suppresses SSH password prompts and
Git Credential Manager prompts when fetching Git repositories using SSH, as it
already did previously for other Git password prompts. Users authenticating to
private Git repos with password-protected SSH may configure
an `ssh-agent` to enable the `go` command to use
password-protected SSH keys.

#### `go` `mod` `download`

When `go` `mod` `download` is invoked without
arguments, it will no longer save sums for downloaded module content to
`go.sum`. It may still make changes to `go.mod` and
`go.sum` needed to load the build list. This is the same as the
behavior in Go 1.15. To save sums for all modules, use `go`
`mod` `download` `all`.

#### `//go:build` lines

The `go` command now understands `//go:build` lines
and prefers them over `// +build` lines. The new syntax uses
boolean expressions, just like Go, and should be less error-prone.
As of this release, the new syntax is fully supported, and all Go files
should be updated to have both forms with the same meaning. To aid in
migration, [`gofmt`](#gofmt) now automatically
synchronizes the two forms. For more details on the syntax and migration plan,
see
[https://golang.org/design/draft-gobuild](/design/draft-gobuild).

#### `go` `run`

`go` `run` now accepts arguments with version suffixes
(for example, `go` `run`
`example.com/cmd@v1.0.0`). This causes `go`
`run` to build and run packages in module-aware mode, ignoring the
`go.mod` file in the current directory or any parent directory, if
there is one. This is useful for running executables without installing them or
without changing dependencies of the current module.

### Gofmt

`gofmt` (and `go` `fmt`) now synchronizes
`//go:build` lines with `// +build` lines. If a file
only has `// +build` lines, they will be moved to the appropriate
location in the file, and matching `//go:build` lines will be
added. Otherwise, `// +build` lines will be overwritten based on
any existing `//go:build` lines. For more information, see
[https://golang.org/design/draft-gobuild](/design/draft-gobuild).

### Vet

#### New warning for mismatched `//go:build` and `// +build` lines

The `vet` tool now verifies that `//go:build` and
`// +build` lines are in the correct part of the file and
synchronized with each other. If they aren't,
[`gofmt`](#gofmt) can be used to fix them. For more
information, see
[https://golang.org/design/draft-gobuild](/design/draft-gobuild).

#### New warning for calling `signal.Notify` on unbuffered channels

The vet tool now warns about calls to [signal.Notify](/pkg/os/signal/#Notify)
with incoming signals being sent to an unbuffered channel. Using an unbuffered channel
risks missing signals sent on them as `signal.Notify` does not block when
sending to a channel. For example:

	c := make(chan os.Signal)
	// signals are sent on c before the channel is read from.
	// This signal may be dropped as c is unbuffered.
	signal.Notify(c, os.Interrupt)

Users of `signal.Notify` should use channels with sufficient buffer space to keep up with the
expected signal rate.

#### New warnings for Is, As and Unwrap methods

The vet tool now warns about methods named `As`, `Is` or `Unwrap`
on types implementing the `error` interface that have a different signature than the
one expected by the `errors` package. The `errors.{As,Is,Unwrap}` functions
expect such methods to implement either `Is(error)` `bool`,
`As(interface{})` `bool`, or `Unwrap()` `error`
respectively. The functions `errors.{As,Is,Unwrap}` will ignore methods with the same
names but a different signature. For example:

	type MyError struct { hint string }
	func (m MyError) Error() string { ... } // MyError implements error.
	func (MyError) Is(target interface{}) bool { ... } // target is interface{} instead of error.
	func Foo() bool {
		x, y := MyError{"A"}, MyError{"B"}
		return errors.Is(x, y) // returns false as x != y and MyError does not have an `Is(error) bool` function.
	}

### Cover

The `cover` tool now uses an optimized parser
from `golang.org/x/tools/cover`, which may be noticeably faster
when parsing large coverage profiles.

---
Source: The Go project, https://go.dev/doc/go1.17. Licence: BSD 3-Clause, text CC BY 4.0.
