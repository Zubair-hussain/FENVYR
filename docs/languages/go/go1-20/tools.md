# Introduction to Go 1.20: Tools

### Go command

The directory `$GOROOT/pkg` no longer stores
pre-compiled package archives for the standard library:
`go` `install` no longer writes them,
the `go` build no longer checks for them,
and the Go distribution no longer ships them.
Instead, packages in the standard library are built as needed
and cached in the build cache, just like packages outside `GOROOT`.
This change reduces the size of the Go distribution and also
avoids C toolchain skew for packages that use cgo.

The implementation of `go` `test` `-json`
has been improved to make it more robust.
Programs that run `go` `test` `-json`
do not need any updates.
Programs that invoke `go` `tool` `test2json`
directly should now run the test binary with `-v=test2json`
(for example, `go` `test` `-v=test2json`
or `./pkg.test` `-test.v=test2json`)
instead of plain `-v`.

A related change to `go` `test` `-json`
is the addition of an event with `Action` set to `start`
at the beginning of each test program's execution.
When running multiple tests using the `go` command,
these start events are guaranteed to be emitted in the same order as
the packages named on the command line.

The `go` command now defines
architecture feature build tags, such as `amd64.v2`,
to allow selecting a package implementation file based on the presence
or absence of a particular architecture feature.
See [`go` `help` `buildconstraint`](/cmd/go#hdr-Build_constraints) for details.

The `go` subcommands now accept
`-C` `` to change directory to \
before performing the command, which may be useful for scripts that need to
execute commands in multiple different modules.

The `go` `build` and `go` `test`
commands no longer accept the `-i` flag,
which has been [deprecated since Go 1.16](/issue/41696).

The `go` `generate` command now accepts
`-skip` `` to skip `//go:generate` directives
matching ``.

The `go` `test` command now accepts
`-skip` `` to skip tests, subtests, or examples
matching ``.

When the main module is located within `GOPATH/src`,
`go` `install` no longer installs libraries for
non-`main` packages to `GOPATH/pkg`,
and `go` `list` no longer reports a `Target`
field for such packages. (In module mode, compiled packages are stored in the
[build cache](https://pkg.go.dev/cmd/go#hdr-Build_and_test_caching)
only, but [a bug](/issue/37015) had caused
the `GOPATH` install targets to unexpectedly remain in effect.)

The `go` `build`, `go` `install`,
and other build-related commands now support a `-pgo` flag that enables
profile-guided optimization, which is described in more detail in the
[Compiler](#compiler) section below.
The `-pgo` flag specifies the file path of the profile.
Specifying `-pgo=auto` causes the `go` command to search
for a file named `default.pgo` in the main package's directory and
use it if present.
This mode currently requires a single main package to be specified on the
command line, but we plan to lift this restriction in a future release.
Specifying `-pgo=off` turns off profile-guided optimization.

The `go` `build`, `go` `install`,
and other build-related commands now support a `-cover`
flag that builds the specified target with code coverage instrumentation.
This is described in more detail in the
[Cover](#cover) section below.

#### `go` `version`

The `go` `version` `-m` command
now supports reading more types of Go binaries, most notably, Windows DLLs
built with `go` `build` `-buildmode=c-shared`
and Linux binaries without execute permission.

### Cgo

The `go` command now disables `cgo` by default
on systems without a C toolchain.
More specifically, when the `CGO_ENABLED` environment variable is unset,
the `CC` environment variable is unset,
and the default C compiler (typically `clang` or `gcc`)
is not found in the path,
`CGO_ENABLED` defaults to `0`.
As always, you can override the default by setting `CGO_ENABLED` explicitly.

The most important effect of the default change is that when Go is installed
on a system without a C compiler, it will now use pure Go builds for packages
in the standard library that use cgo, instead of using pre-distributed package archives
(which have been removed, as [noted above](#go-command))
or attempting to use cgo and failing.
This makes Go work better in some minimal container environments
as well as on macOS, where pre-distributed package archives have
not been used for cgo-based packages since Go 1.16.

The packages in the standard library that use cgo are [`net`](/pkg/net/),
[`os/user`](/pkg/os/user/), and
[`plugin`](/pkg/plugin/).
On macOS, the `net` and `os/user` packages have been rewritten not to use cgo:
the same code is now used for cgo and non-cgo builds as well as cross-compiled builds.
On Windows, the `net` and `os/user` packages have never used cgo.
On other systems, builds with cgo disabled will use a pure Go version of these packages.

A consequence is that, on macOS, if Go code that uses
the `net` package is built
with `-buildmode=c-archive`, linking the resulting
archive into a C program requires passing `-lresolv` when
linking the C code.

On macOS, the race detector has been rewritten not to use cgo:
race-detector-enabled programs can be built and run without Xcode.
On Linux and other Unix systems, and on Windows, a host C toolchain
is required to use the race detector.

### Cover

Go 1.20 supports collecting code coverage profiles for programs
(applications and integration tests), as opposed to just unit tests.

To collect coverage data for a program, build it with `go`
`build`'s `-cover` flag, then run the resulting
binary with the environment variable `GOCOVERDIR` set
to an output directory for coverage profiles.
See the
['coverage for integration tests' landing page](/doc/build-cover) for more on how to get started.
For details on the design and implementation, see the
[proposal](/issue/51430).

### Vet

#### Improved detection of loop variable capture by nested functions

The `vet` tool now reports references to loop variables following
a call to [`T.Parallel()`](/pkg/testing/#T.Parallel)
within subtest function bodies. Such references may observe the value of the
variable from a different iteration (typically causing test cases to be
skipped) or an invalid state due to unsynchronized concurrent access.

The tool also detects reference mistakes in more places. Previously it would
only consider the last statement of the loop body, but now it recursively
inspects the last statements within if, switch, and select statements.

#### New diagnostic for incorrect time formats

The vet tool now reports use of the time format 2006-02-01 (yyyy-dd-mm)
with [`Time.Format`](/pkg/time/#Time.Format) and
[`time.Parse`](/pkg/time/#Parse).
This format does not appear in common date standards, but is frequently
used by mistake when attempting to use the ISO 8601 date format
(yyyy-mm-dd).

---
Source: The Go project, https://go.dev/doc/go1.20. Licence: BSD 3-Clause, text CC BY 4.0.
