# Introduction to Go 1.16: Tools

### Go command

#### Modules

Module-aware mode is enabled by default, regardless of whether a
`go.mod` file is present in the current working directory or a
parent directory. More precisely, the `GO111MODULE` environment
variable now defaults to `on`. To switch to the previous behavior,
set `GO111MODULE` to `auto`.

Build commands like `go` `build` and `go`
`test` no longer modify `go.mod` and `go.sum`
by default. Instead, they report an error if a module requirement or checksum
needs to be added or updated (as if the `-mod=readonly` flag were
used). Module requirements and sums may be adjusted with `go`
`mod` `tidy` or `go` `get`.

`go` `install` now accepts arguments with
version suffixes (for example, `go` `install`
`example.com/cmd@v1.0.0`). This causes `go`
`install` to build and install packages in module-aware mode,
ignoring the `go.mod` file in the current directory or any parent
directory, if there is one. This is useful for installing executables without
affecting the dependencies of the main module.

`go` `install`, with or without a version suffix (as
described above), is now the recommended way to build and install packages in
module mode. `go` `get` should be used with the
`-d` flag to adjust the current module's dependencies without
building packages, and use of `go` `get` to build and
install packages is deprecated. In a future release, the `-d` flag
will always be enabled.

`retract` directives may now be used in a `go.mod` file
to indicate that certain published versions of the module should not be used
by other modules. A module author may retract a version after a severe problem
is discovered or if the version was published unintentionally.

The `go` `mod` `vendor`
and `go` `mod` `tidy` subcommands now accept
the `-e` flag, which instructs them to proceed despite errors in
resolving missing packages.

The `go` command now ignores requirements on module versions
excluded by `exclude` directives in the main module. Previously,
the `go` command used the next version higher than an excluded
version, but that version could change over time, resulting in
non-reproducible builds.

In module mode, the `go` command now disallows import paths that
include non-ASCII characters or path elements with a leading dot character
(`.`). Module paths with these characters were already disallowed
(see [Module paths and versions](/ref/mod#go-mod-file-ident)),
so this change affects only paths within module subdirectories.

#### Embedding Files

The `go` command now supports including
static files and file trees as part of the final executable,
using the new `//go:embed` directive.
See the documentation for the new
[`embed`](/pkg/embed/)
package for details.

#### `go` `test`

When using `go` `test`, a test that
calls `os.Exit(0)` during execution of a test function
will now be considered to fail.
This will help catch cases in which a test calls code that calls
`os.Exit(0)` and thereby stops running all future tests.
If a `TestMain` function calls `os.Exit(0)`
that is still considered to be a passing test.

`go` `test` reports an error when the `-c`
or `-i` flags are used together with unknown flags. Normally,
unknown flags are passed to tests, but when `-c` or `-i`
are used, tests are not run.

#### `go` `get`

The `go` `get` `-insecure` flag is
deprecated and will be removed in a future version. This flag permits
fetching from repositories and resolving custom domains using insecure
schemes such as HTTP, and also bypasses module sum validation using the
checksum database. To permit the use of insecure schemes, use the
`GOINSECURE` environment variable instead. To bypass module
sum validation, use `GOPRIVATE` or `GONOSUMDB`.
See `go` `help` `environment` for details.

`go` `get` `example.com/mod@patch` now
requires that some version of `example.com/mod` already be
required by the main module.
(However, `go` `get` `-u=patch` continues
to patch even newly-added dependencies.)

#### `GOVCS` environment variable

`GOVCS` is a new environment variable that limits which version
control tools the `go` command may use to download source code.
This mitigates security issues with tools that are typically used in trusted,
authenticated environments. By default, `git` and `hg`
may be used to download code from any repository. `svn`,
`bzr`, and `fossil` may only be used to download code
from repositories with module paths or package paths matching patterns in
the `GOPRIVATE` environment variable. See
[`go`
`help` `vcs`](/cmd/go/#hdr-Controlling_version_control_with_GOVCS) for details.

#### The `all` pattern

When the main module's `go.mod` file
declares `go` `1.16` or higher, the `all`
package pattern now matches only those packages that are transitively imported
by a package or test found in the main module. (Packages imported by _tests
of_ packages imported by the main module are no longer included.) This is
the same set of packages retained
by `go` `mod` `vendor` since Go 1.11.

#### The `-toolexec` build flag

When the `-toolexec` build flag is specified to use a program when
invoking toolchain programs like compile or asm, the environment variable
`TOOLEXEC_IMPORTPATH` is now set to the import path of the package
being built.

#### The `-i` build flag

The `-i` flag accepted by `go` `build`,
`go` `install`, and `go` `test` is
now deprecated. The `-i` flag instructs the `go` command
to install packages imported by packages named on the command line. Since
the build cache was introduced in Go 1.10, the `-i` flag no longer
has a significant effect on build times, and it causes errors when the install
directory is not writable.

#### The `list` command

When the `-export` flag is specified, the `BuildID`
field is now set to the build ID of the compiled package. This is equivalent
to running `go` `tool` `buildid` on
`go` `list` `-exported` `-f` `{{.Export}}`,
but without the extra step.

#### The `-overlay` flag

The `-overlay` flag specifies a JSON configuration file containing
a set of file path replacements. The `-overlay` flag may be used
with all build commands and `go` `mod` subcommands.
It is primarily intended to be used by editor tooling such as gopls to
understand the effects of unsaved changes to source files. The config file
maps actual file paths to replacement file paths and the `go`
command and its builds will run as if the actual file paths exist with the
contents given by the replacement file paths, or don't exist if the replacement
file paths are empty.

### Cgo

The [cgo](/cmd/cgo) tool will no longer try to translate
C struct bitfields into Go struct fields, even if their size can be
represented in Go. The order in which C bitfields appear in memory
is implementation dependent, so in some cases the cgo tool produced
results that were silently incorrect.

### Vet

#### New warning for invalid testing.T use in goroutines

The vet tool now warns about invalid calls to the `testing.T`
method `Fatal` from within a goroutine created during the test.
This also warns on calls to `Fatalf`, `FailNow`, and
`Skip{,f,Now}` methods on `testing.T` tests or
`testing.B` benchmarks.

Calls to these methods stop the execution of the created goroutine and not
the `Test*` or `Benchmark*` function. So these are
[required](/pkg/testing/#T.FailNow) to be called by the goroutine
running the test or benchmark function. For example:

	func TestFoo(t *testing.T) {
	    go func() {
	        if condition() {
	            t.Fatal("oops") // This exits the inner func instead of TestFoo.
	        }
	        ...
	    }()
	}

Code calling `t.Fatal` (or a similar method) from a created
goroutine should be rewritten to signal the test failure using
`t.Error` and exit the goroutine early using an alternative
method, such as using a `return` statement. The previous example
could be rewritten as:

	func TestFoo(t *testing.T) {
	    go func() {
	        if condition() {
	            t.Error("oops")
	            return
	        }
	        ...
	    }()
	}

#### New warning for frame pointer

The vet tool now warns about amd64 assembly that clobbers the BP
register (the frame pointer) without saving and restoring it,
contrary to the calling convention. Code that doesn't preserve the
BP register must be modified to either not use BP at all or preserve
BP by saving and restoring it. An easy way to preserve BP is to set
the frame size to a nonzero value, which causes the generated
prologue and epilogue to preserve the BP register for you.
See [CL 248260](/cl/248260) for example
fixes.

#### New warning for asn1.Unmarshal

The vet tool now warns about incorrectly passing a non-pointer or nil argument to
[`asn1.Unmarshal`](/pkg/encoding/asn1/#Unmarshal).
This is like the existing checks for
[`encoding/json.Unmarshal`](/pkg/encoding/json/#Unmarshal)
and [`encoding/xml.Unmarshal`](/pkg/encoding/xml/#Unmarshal).

---
Source: The Go project, https://go.dev/doc/go1.16. Licence: BSD 3-Clause, text CC BY 4.0.
