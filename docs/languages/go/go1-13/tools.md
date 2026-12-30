# Introduction to Go 1.13: Tools

### Modules

#### Environment variables

The [`GO111MODULE`](/cmd/go/#hdr-Module_support)
environment variable continues to default to `auto`, but
the `auto` setting now activates the module-aware mode of
the `go` command whenever the current working directory contains,
or is below a directory containing, a `go.mod` file — even if the
current directory is within `GOPATH/src`. This change simplifies
the migration of existing code within `GOPATH/src` and the ongoing
maintenance of module-aware packages alongside non-module-aware importers.

The new
[`GOPRIVATE`](/cmd/go/#hdr-Module_configuration_for_non_public_modules)
environment variable indicates module paths that are not publicly available.
It serves as the default value for the lower-level `GONOPROXY`
and `GONOSUMDB` variables, which provide finer-grained control over
which modules are fetched via proxy and verified using the checksum database.

The [`GOPROXY`
environment variable](/cmd/go/#hdr-Module_downloading_and_verification) may now be set to a comma-separated list of proxy
URLs or the special token `direct`, and
its [default value](#introduction) is
now `https://proxy.golang.org,direct`. When resolving a package
path to its containing module, the `go` command will try all
candidate module paths on each proxy in the list in succession. An unreachable
proxy or HTTP status code other than 404 or 410 terminates the search without
consulting the remaining proxies.

The new
[`GOSUMDB`](/cmd/go/#hdr-Module_authentication_failures)
environment variable identifies the name, and optionally the public key and
server URL, of the database to consult for checksums of modules that are not
yet listed in the main module's `go.sum` file.
If `GOSUMDB` does not include an explicit URL, the URL is chosen by
probing the `GOPROXY` URLs for an endpoint indicating support for
the checksum database, falling back to a direct connection to the named
database if it is not supported by any proxy. If `GOSUMDB` is set
to `off`, the checksum database is not consulted and only the
existing checksums in the `go.sum` file are verified.

Users who cannot reach the default proxy and checksum database (for example,
due to a firewalled or sandboxed configuration) may disable their use by
setting `GOPROXY` to `direct`, and/or
`GOSUMDB` to `off`.
[`go` `env` `-w`](#go-env-w)
can be used to set the default values for these variables independent of
platform:

	go env -w GOPROXY=direct
	go env -w GOSUMDB=off

#### `go` `get`

In module-aware mode,
[`go` `get`](/cmd/go/#hdr-Add_dependencies_to_current_module_and_install_them)
with the `-u` flag now updates a smaller set of modules that is
more consistent with the set of packages updated by
`go` `get` `-u` in GOPATH mode.
`go` `get` `-u` continues to update the
modules and packages named on the command line, but additionally updates only
the modules containing the packages _imported by_ the named packages,
rather than the transitive module requirements of the modules containing the
named packages.

Note in particular that `go` `get` `-u`
(without additional arguments) now updates only the transitive imports of the
package in the current directory. To instead update all of the packages
transitively imported by the main module (including test dependencies), use
`go` `get` `-u` `all`.

As a result of the above changes to
`go` `get` `-u`, the
`go` `get` subcommand no longer supports
the `-m` flag, which caused `go` `get` to
stop before loading packages. The `-d` flag remains supported, and
continues to cause `go` `get` to stop after downloading
the source code needed to build dependencies of the named packages.

By default, `go` `get` `-u` in module mode
upgrades only non-test dependencies, as in GOPATH mode. It now also accepts
the `-t` flag, which (as in GOPATH mode)
causes `go` `get` to include the packages imported
by _tests of_ the packages named on the command line.

In module-aware mode, the `go` `get` subcommand now
supports the version suffix `@patch`. The `@patch`
suffix indicates that the named module, or module containing the named
package, should be updated to the highest patch release with the same
major and minor versions as the version found in the build list.

If a module passed as an argument to `go` `get`
without a version suffix is already required at a newer version than the
latest released version, it will remain at the newer version. This is
consistent with the behavior of the `-u` flag for module
dependencies. This prevents unexpected downgrades from pre-release versions.
The new version suffix `@upgrade` explicitly requests this
behavior. `@latest` explicitly requests the latest version
regardless of the current version.

#### Version validation

When extracting a module from a version control system, the `go`
command now performs additional validation on the requested version string.

The `+incompatible` version annotation bypasses the requirement
of [semantic
import versioning](/cmd/go/#hdr-Module_compatibility_and_semantic_versioning) for repositories that predate the introduction of
modules. The `go` command now verifies that such a version does not
include an explicit `go.mod` file.

The `go` command now verifies the mapping
between [pseudo-versions](/cmd/go/#hdr-Pseudo_versions) and
version-control metadata. Specifically:

  - The version prefix must be of the form `vX.0.0`, or derived
    from a tag on an ancestor of the named revision, or derived from a tag that
    includes [build metadata](https://semver.org/#spec-item-10) on
    the named revision itself.
  - The date string must match the UTC timestamp of the revision.
  - The short name of the revision must use the same number of characters as
    what the `go` command would generate. (For SHA-1 hashes as used
    by `git`, a 12-digit prefix.)

If a `require` directive in the
[main module](/cmd/go/#hdr-The_main_module_and_the_build_list) uses
an invalid pseudo-version, it can usually be corrected by redacting the
version to just the commit hash and re-running a `go` command, such
as `go` `list` `-m` `all`
or `go` `mod` `tidy`. For example,

	require github.com/docker/docker v1.14.0-0.20190319215453-e7b5f7dbe98c

can be redacted to

	require github.com/docker/docker e7b5f7dbe98c

which currently resolves to

	require github.com/docker/docker v0.7.3-0.20190319215453-e7b5f7dbe98c

If one of the transitive dependencies of the main module requires an invalid
version or pseudo-version, the invalid version can be replaced with a valid
one using a
[`replace` directive](/cmd/go/#hdr-The_go_mod_file) in
the `go.mod` file of the main module. If the replacement is a
commit hash, it will be resolved to the appropriate pseudo-version as above.
For example,

	replace github.com/docker/docker v1.14.0-0.20190319215453-e7b5f7dbe98c => github.com/docker/docker e7b5f7dbe98c

currently resolves to

	replace github.com/docker/docker v1.14.0-0.20190319215453-e7b5f7dbe98c => github.com/docker/docker v0.7.3-0.20190319215453-e7b5f7dbe98c

### Go command

The [`go` `env`](/cmd/go/#hdr-Environment_variables)
command now accepts a `-w` flag to set the per-user default value
of an environment variable recognized by the
`go` command, and a corresponding `-u` flag to unset a
previously-set default. Defaults set via
`go` `env` `-w` are stored in the
`go/env` file within
[`os.UserConfigDir()`](/pkg/os/#UserConfigDir).

The [
`go` `version`](/cmd/go/#hdr-Print_Go_version) command now accepts arguments naming
executables and directories. When invoked on an executable,
`go` `version` prints the version of Go used to build
the executable. If the `-m` flag is used,
`go` `version` prints the executable's embedded module
version information, if available. When invoked on a directory,
`go` `version` prints information about executables
contained in the directory and its subdirectories.

The new [`go`
`build` flag](/cmd/go/#hdr-Compile_packages_and_dependencies) `-trimpath` removes all file system paths
from the compiled executable, to improve build reproducibility.

If the `-o` flag passed to `go` `build`
refers to an existing directory, `go` `build` will now
write executable files within that directory for `main` packages
matching its package arguments.

The `go` `build` flag `-tags` now takes a
comma-separated list of build tags, to allow for multiple tags in
[`GOFLAGS`](/cmd/go/#hdr-Environment_variables). The
space-separated form is deprecated but still recognized and will be maintained.

[`go`
`generate`](/cmd/go/#hdr-Generate_Go_files_by_processing_source) now sets the `generate` build tag so that
files may be searched for directives but ignored during build.

As [announced](/doc/go1.12#binary-only) in the Go 1.12 release
notes, binary-only packages are no longer supported. Building a binary-only
package (marked with a `//go:binary-only-package` comment) now
results in an error.

### Compiler toolchain

The compiler has a new implementation of escape analysis that is
more precise. For most Go code should be an improvement (in other
words, more Go variables and expressions allocated on the stack
instead of heap). However, this increased precision may also break
invalid code that happened to work before (for example, code that
violates
the [`unsafe.Pointer`
safety rules](/pkg/unsafe/#Pointer)). If you notice any regressions that appear
related, the old escape analysis pass can be re-enabled
with `go` `build` `-gcflags=all=-newescape=false`.
The option to use the old escape analysis will be removed in a
future release.

The compiler no longer emits floating point or complex constants
to `go_asm.h` files. These have always been emitted in a
form that could not be used as numeric constant in assembly code.

### Assembler

The assembler now supports many of the atomic instructions
introduced in ARM v8.1.

### gofmt

`gofmt` (and with that `go fmt`) now canonicalizes
number literal prefixes and exponents to use lower-case letters, but
leaves hexadecimal digits alone. This improves readability when using the new octal prefix
(`0O` becomes `0o`), and the rewrite is applied consistently.
`gofmt` now also removes unnecessary leading zeroes from a decimal integer
imaginary literal. (For backwards-compatibility, an integer imaginary literal
starting with `0` is considered a decimal, not an octal number.
Removing superfluous leading zeroes avoids potential confusion.)
For instance, `0B1010`, `0XabcDEF`, `0O660`,
`1.2E3`, and `01i` become `0b1010`, `0xabcDEF`,
`0o660`, `1.2e3`, and `1i` after applying `gofmt`.

### `godoc` and `go` `doc`

The `godoc` webserver is no longer included in the main binary distribution.
To run the `godoc` webserver locally, manually install it first:

	go get golang.org/x/tools/cmd/godoc
	godoc

The
[`go` `doc`](/cmd/go/#hdr-Show_documentation_for_package_or_symbol)
command now always includes the package clause in its output, except for
commands. This replaces the previous behavior where a heuristic was used,
causing the package clause to be omitted under certain conditions.

---
Source: The Go project, https://go.dev/doc/go1.13. Licence: BSD 3-Clause, text CC BY 4.0.
