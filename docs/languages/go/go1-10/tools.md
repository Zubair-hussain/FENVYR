# Introduction to Go 1.10: Tools

### Default GOROOT & GOTMPDIR

If the environment variable `$GOROOT` is unset,
the go tool previously used the default `GOROOT`
set during toolchain compilation.
Now, before falling back to that default, the go tool attempts to
deduce `GOROOT` from its own executable path.
This allows binary distributions to be unpacked anywhere in the
file system and then be used without setting `GOROOT`
explicitly.

By default, the go tool creates its temporary files and directories
in the system temporary directory (for example, `$TMPDIR` on Unix).
If the new environment variable `$GOTMPDIR` is set,
the go tool will create its temporary files and directories in that directory instead.

### Build & Install

The `go` `build` command now detects out-of-date packages
purely based on the content of source files, specified build flags, and metadata stored in the compiled packages.
Modification times are no longer consulted or relevant.
The old advice to add `-a` to force a rebuild in cases where
the modification times were misleading for one reason or another
(for example, changes in build flags) is no longer necessary:
builds now always detect when packages must be rebuilt.
(If you observe otherwise, please file a bug.)

The `go` `build` `-asmflags`, `-gcflags`, `-gccgoflags`, and `-ldflags` options
now apply by default only to the packages listed directly on the command line.
For example, `go` `build` `-gcflags=-m` `mypkg`
passes the compiler the `-m` flag when building `mypkg`
but not its dependencies.
The new, more general form `-asmflags=pattern=flags` (and similarly for the others)
applies the `flags` only to the packages matching the pattern.
For example: `go` `install` `-ldflags=cmd/gofmt=-X=main.version=1.2.3` `cmd/...`
installs all the commands matching `cmd/...` but only applies the `-X` option
to the linker flags for `cmd/gofmt`.
For more details, see [`go` `help` `build`](/cmd/go/#hdr-Compile_packages_and_dependencies).

The `go` `build` command now maintains a cache of
recently built packages, separate from the installed packages in `$GOROOT/pkg` or `$GOPATH/pkg`.
The effect of the cache should be to speed builds that do not explicitly install packages
or when switching between different copies of source code (for example, when changing
back and forth between different branches in a version control system).
The old advice to add the `-i` flag for speed, as in `go` `build` `-i`
or `go` `test` `-i`,
is no longer necessary: builds run just as fast without `-i`.
For more details, see [`go` `help` `cache`](/cmd/go/#hdr-Build_and_test_caching).

The `go` `install` command now installs only the
packages and commands listed directly on the command line.
For example, `go` `install` `cmd/gofmt`
installs the gofmt program but not any of the packages on which it depends.
The new build cache makes future commands still run as quickly as if the
dependencies had been installed.
To force the installation of dependencies, use the new
`go` `install` `-i` flag.
Installing dependency packages should not be necessary in general,
and the very concept of installed packages may disappear in a future release.

Many details of the `go` `build` implementation have changed to support these improvements.
One new requirement implied by these changes is that
binary-only packages must now declare accurate import blocks in their
stub source code, so that those imports can be made available when
linking a program using the binary-only package.
For more details, see [`go` `help` `filetype`](/cmd/go/#hdr-File_types).

### Test

The `go` `test` command now caches test results:
if the test executable and command line match a previous run
and the files and environment variables consulted by that run
have not changed either, `go` `test` will print
the previous test output, replacing the elapsed time with the string “(cached).”
Test caching applies only to successful test results;
only to `go` `test`
commands with an explicit list of packages; and
only to command lines using a subset of the
`-cpu`, `-list`, `-parallel`,
`-run`, `-short`, and `-v` test flags.
The idiomatic way to bypass test caching is to use `-count=1`.

The `go` `test` command now automatically runs
`go` `vet` on the package being tested,
to identify significant problems before running the test.
Any such problems are treated like build errors and prevent execution of the test.
Only a high-confidence subset of the available `go` `vet`
checks are enabled for this automatic check.
To disable the running of `go` `vet`, use
`go` `test` `-vet=off`.

The `go` `test` `-coverpkg` flag now
interprets its argument as a comma-separated list of patterns to match against
the dependencies of each test, not as a list of packages to load anew.
For example, `go` `test` `-coverpkg=all`
is now a meaningful way to run a test with coverage enabled for the test package
and all its dependencies.
Also, the `go` `test` `-coverprofile` option is now
supported when running multiple tests.

In case of failure due to timeout, tests are now more likely to write their profiles before exiting.

The `go` `test` command now always
merges the standard output and standard error from a given test binary execution
and writes both to `go` `test`'s standard output.
In past releases, `go` `test` only applied this
merging most of the time.

The `go` `test` `-v` output
now includes `PAUSE` and `CONT` status update
lines to mark when [parallel tests](/pkg/testing/#T.Parallel) pause and continue.

The new `go` `test` `-failfast` flag
disables running additional tests after any test fails.
Note that tests running in parallel with the failing test are allowed to complete.

Finally, the new `go` `test` `-json` flag
filters test output through the new command
`go` `tool` `test2json`
to produce a machine-readable JSON-formatted description of test execution.
This allows the creation of rich presentations of test execution
in IDEs and other tools.

For more details about all these changes,
see [`go` `help` `test`](/cmd/go/#hdr-Test_packages)
and the [test2json documentation](/cmd/test2json/).

### Cgo

Options specified by cgo using `#cgo CFLAGS` and the like
are now checked against a list of permitted options.
This closes a security hole in which a downloaded package uses
compiler options like
`-fplugin`
to run arbitrary code on the machine where it is being built.
This can cause a build error such as `invalid flag in #cgo CFLAGS`.
For more background, and how to handle this error, see
[https://golang.org/s/invalidflag](/s/invalidflag).

Cgo now implements a C typedef like “`typedef` `X` `Y`” using a Go type alias,
so that Go code may use the types `C.X` and `C.Y` interchangeably.
It also now supports the use of niladic function-like macros.
Also, the documentation has been updated to clarify that
Go structs and Go arrays are not supported in the type signatures of cgo-exported functions.

Cgo now supports direct access to Go string values from C.
Functions in the C preamble may use the type `_GoString_`
to accept a Go string as an argument.
C code may call `_GoStringLen` and `_GoStringPtr`
for direct access to the contents of the string.
A value of type `_GoString_`
may be passed in a call to an exported Go function that takes an argument of Go type `string`.

During toolchain bootstrap, the environment variables `CC` and `CC_FOR_TARGET` specify
the default C compiler that the resulting toolchain will use for host and target builds, respectively.
However, if the toolchain will be used with multiple targets, it may be necessary to specify a different C compiler for each
(for example, a different compiler for `darwin/arm64` versus `linux/ppc64le`).
The new set of environment variables `CC\_FOR\__goos_\__goarch_`
allows specifying a different default C compiler for each target.
Note that these variables only apply during toolchain bootstrap,
to set the defaults used by the resulting toolchain.
Later `go` `build` commands use the `CC` environment
variable or else the built-in default.

Cgo now translates some C types that would normally map to a pointer
type in Go, to a `uintptr` instead. These types include
the `CFTypeRef` hierarchy in Darwin's CoreFoundation
framework and the `jobject` hierarchy in Java's JNI
interface.

These types must be `uintptr` on the Go side because they
would otherwise confuse the Go garbage collector; they are sometimes
not really pointers but data structures encoded in a pointer-sized integer.
Pointers to Go memory must not be stored in these `uintptr` values.

Because of this change, values of the affected types need to be
zero-initialized with the constant `0` instead of the
constant `nil`. Go 1.10 provides `gofix`
modules to help with that rewrite:

	go tool fix -r cftype
	go tool fix -r jni

For more details, see the [cgo documentation](/cmd/cgo/).

### Doc

The `go` `doc` tool now adds functions returning slices of `T` or `*T`
to the display of type `T`, similar to the existing behavior for functions returning single `T` or `*T` results.
For example:

	$ go doc mail.Address
	package mail // import "net/mail"

	type Address struct {
		Name    string
		Address string
	}
	    Address represents a single mail address.

	func ParseAddress(address string) (*Address, error)
	func ParseAddressList(list string) ([]*Address, error)
	func (a *Address) String() string
	$

Previously, `ParseAddressList` was only shown in the package overview (`go` `doc` `mail`).

### Fix

The `go` `fix` tool now replaces imports of `"golang.org/x/net/context"`
with `"context"`.
(Forwarding aliases in the former make it completely equivalent to the latter when using Go 1.9 or later.)

### Get

The `go` `get` command now supports Fossil source code repositories.

### Pprof

The blocking and mutex profiles produced by the `runtime/pprof` package
now include symbol information, so they can be viewed
in `go` `tool` `pprof`
without the binary that produced the profile.
(All other profile types were changed to include symbol information in Go 1.9.)

The [`go` `tool` `pprof`](/cmd/pprof/)
profile visualizer has been updated to git version 9e20b5b (2017-11-08)
from [github.com/google/pprof](https://github.com/google/pprof),
which includes an updated web interface.

### Vet

The [`go` `vet`](/cmd/vet/) command now always has access to
complete, up-to-date type information when checking packages, even for packages using cgo or vendored imports.
The reports should be more accurate as a result.
Note that only `go` `vet` has access to this information;
the more low-level `go` `tool` `vet` does not
and should be avoided except when working on `vet` itself.
(As of Go 1.9, `go` `vet` provides access to all the same flags as
`go` `tool` `vet`.)

### Diagnostics

This release includes a new [overview of available Go program diagnostic tools](/doc/diagnostics.html).

### Gofmt

Two minor details of the default formatting of Go source code have changed.
First, certain complex three-index slice expressions previously formatted like
`x[i+1` `:` `j:k]` and now
format with more consistent spacing: `x[i+1` `:` `j` `:` `k]`.
Second, single-method interface literals written on a single line,
which are sometimes used in type assertions,
are no longer split onto multiple lines.

Note that these kinds of minor updates to gofmt are expected from time to time.
In general, we recommend against building systems that check that source code
matches the output of a specific version of gofmt.
For example, a continuous integration test that fails if any code already checked into
a repository is not “properly formatted” is inherently fragile and not recommended.

If multiple programs must agree about which version of gofmt is used to format a source file,
we recommend that they do this by arranging to invoke the same gofmt binary.
For example, in the Go open source repository, our Git pre-commit hook is written in Go
and could import `go/format` directly, but instead it invokes the `gofmt`
binary found in the current path, so that the pre-commit hook need not be recompiled
each time `gofmt` changes.

### Compiler Toolchain

The compiler includes many improvements to the performance of generated code,
spread fairly evenly across the supported architectures.

The DWARF debug information recorded in binaries has been improved in a few ways:
constant values are now recorded;
line number information is more accurate, making source-level stepping through a program work better;
and each package is now presented as its own DWARF compilation unit.

The various [build modes](https://docs.google.com/document/d/1nr-TQHw_er6GOQRsF6T43GGhFDelrAP0NqSS_00RgZQ/edit)
have been ported to more systems.
Specifically, `c-shared` now works on `linux/ppc64le`, `windows/386`, and `windows/amd64`;
`pie` now works on `darwin/amd64` and also forces the use of external linking on all systems;
and `plugin` now works on `linux/ppc64le` and `darwin/amd64`.

The `linux/ppc64le` port now requires the use of external linking
with any programs that use cgo, even uses by the standard library.

### Assembler

For the ARM 32-bit port, the assembler now supports the instructions
`BFC`,
`BFI`,
`BFX`,
`BFXU`,
`FMULAD`,
`FMULAF`,
`FMULSD`,
`FMULSF`,
`FNMULAD`,
`FNMULAF`,
`FNMULSD`,
`FNMULSF`,
`MULAD`,
`MULAF`,
`MULSD`,
`MULSF`,
`NMULAD`,
`NMULAF`,
`NMULD`,
`NMULF`,
`NMULSD`,
`NMULSF`,
`XTAB`,
`XTABU`,
`XTAH`,
and
`XTAHU`.

For the ARM 64-bit port, the assembler now supports the
`VADD`,
`VADDP`,
`VADDV`,
`VAND`,
`VCMEQ`,
`VDUP`,
`VEOR`,
`VLD1`,
`VMOV`,
`VMOVI`,
`VMOVS`,
`VORR`,
`VREV32`,
and
`VST1`
instructions.

For the PowerPC 64-bit port, the assembler now supports the POWER9 instructions
`ADDEX`,
`CMPEQB`,
`COPY`,
`DARN`,
`LDMX`,
`MADDHD`,
`MADDHDU`,
`MADDLD`,
`MFVSRLD`,
`MTVSRDD`,
`MTVSRWS`,
`PASTECC`,
`VCMPNEZB`,
`VCMPNEZBCC`,
and
`VMSUMUDM`.

For the S390X port, the assembler now supports the
`TMHH`,
`TMHL`,
`TMLH`,
and
`TMLL`
instructions.

For the X86 64-bit port, the assembler now supports 359 new instructions,
including the full AVX, AVX2, BMI, BMI2, F16C, FMA3, SSE2, SSE3, SSSE3, SSE4.1, and SSE4.2 extension sets.
The assembler also no longer implements `MOVL` `$0,` `AX`
as an `XORL` instruction,
to avoid clearing the condition flags unexpectedly.

### Gccgo

Due to the alignment of Go's semiannual release schedule with GCC's
annual release schedule,
GCC release 7 contains the Go 1.8.3 version of gccgo.
We expect that the next release, GCC 8, will contain the Go 1.10
version of gccgo.

---
Source: The Go project, https://go.dev/doc/go1.10. Licence: BSD 3-Clause, text CC BY 4.0.
