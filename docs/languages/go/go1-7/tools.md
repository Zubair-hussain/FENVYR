# Introduction to Go 1.7: Tools

### Assembler

For 64-bit ARM systems, the vector register names have been
corrected to `V0` through `V31`;
previous releases incorrectly referred to them as `V32` through `V63`.

For 64-bit x86 systems, the following instructions have been added:
`PCMPESTRI`,
`RORXL`,
`RORXQ`,
`VINSERTI128`,
`VPADDD`,
`VPADDQ`,
`VPALIGNR`,
`VPBLENDD`,
`VPERM2F128`,
`VPERM2I128`,
`VPOR`,
`VPSHUFB`,
`VPSHUFD`,
`VPSLLD`,
`VPSLLDQ`,
`VPSLLQ`,
`VPSRLD`,
`VPSRLDQ`,
and
`VPSRLQ`.

### Compiler Toolchain

This release includes a new code generation back end for 64-bit x86 systems,
following a [proposal from 2015](/s/go17ssa)
that has been under development since then.
The new back end, based on
[SSA](https://en.wikipedia.org/wiki/Static_single_assignment_form),
generates more compact, more efficient code
and provides a better platform for optimizations
such as bounds check elimination.
The new back end reduces the CPU time required by
our benchmark programs by 5-35%.

For this release, the new back end can be disabled by passing
`-ssa=0` to the compiler.
If you find that your program compiles or runs successfully
only with the new back end disabled, please
[file a bug report](/issue/new).

The format of exported metadata written by the compiler in package archives has changed:
the old textual format has been replaced by a more compact binary format.
This results in somewhat smaller package archives and fixes a few
long-standing corner case bugs.

For this release, the new export format can be disabled by passing
`-newexport=0` to the compiler.
If you find that your program compiles or runs successfully
only with the new export format disabled, please
[file a bug report](/issue/new).

The linker's `-X` option no longer supports the unusual two-argument form
`-X` `name` `value`,
as [announced](/doc/go1.6#compiler) in the Go 1.6 release
and in warnings printed by the linker.
Use `-X` `name=value` instead.

The compiler and linker have been optimized and run significantly faster in this release than in Go 1.6,
although they are still slower than we would like and will continue to be optimized in future releases.

Due to changes across the compiler toolchain and standard library,
binaries built with this release should typically be smaller than binaries
built with Go 1.6,
sometimes by as much as 20-30%.

On x86-64 systems, Go programs now maintain stack frame pointers
as expected by profiling tools like Linux's perf and Intel's VTune,
making it easier to analyze and optimize Go programs using these tools.
The frame pointer maintenance has a small run-time overhead that varies
but averages around 2%. We hope to reduce this cost in future releases.
To build a toolchain that does not use frame pointers, set
`GOEXPERIMENT=noframepointer` when running
`make.bash`, `make.bat`, or `make.rc`.

### Cgo

Packages using [cgo](/cmd/cgo/) may now include
Fortran source files (in addition to C, C++, Objective C, and SWIG),
although the Go bindings must still use C language APIs.

Go bindings may now use a new helper function `C.CBytes`.
In contrast to `C.CString`, which takes a Go `string`
and returns a `*C.byte` (a C `char*`),
`C.CBytes` takes a Go `[]byte`
and returns an `unsafe.Pointer` (a C `void*`).

Packages and binaries built using `cgo` have in past releases
produced different output on each build,
due to the embedding of temporary directory names.
When using this release with
new enough versions of GCC or Clang
(those that support the `-fdebug-prefix-map` option),
those builds should finally be deterministic.

### Gccgo

Due to the alignment of Go's semiannual release schedule with GCC's annual release schedule,
GCC release 6 contains the Go 1.6.1 version of gccgo.
The next release, GCC 7, will likely have the Go 1.8 version of gccgo.

### Go command

The [`go`](/cmd/go/) command's basic operation
is unchanged, but there are a number of changes worth noting.

This release removes support for the `GO15VENDOREXPERIMENT` environment variable,
as [announced](/doc/go1.6#go_command) in the Go 1.6 release.
[Vendoring support](/s/go15vendor)
is now a standard feature of the `go` command and toolchain.

The `Package` data structure made available to
“`go` `list`” now includes a
`StaleReason` field explaining why a particular package
is or is not considered stale (in need of rebuilding).
This field is available to the `-f` or `-json`
options and is useful for understanding why a target is being rebuilt.

The “`go` `get`” command now supports
import paths referring to `git.openstack.org`.

This release adds experimental, minimal support for building programs using
[binary-only packages](/pkg/go/build#hdr-Binary_Only_Packages),
packages distributed in binary form
without the corresponding source code.
This feature is needed in some commercial settings
but is not intended to be fully integrated into the rest of the toolchain.
For example, tools that assume access to complete source code
will not work with such packages, and there are no plans to support
such packages in the “`go` `get`” command.

### Go doc

The “`go` `doc`” command
now groups constructors with the type they construct,
following [`godoc`](/cmd/godoc/).

### Go vet

The “`go` `vet`” command
has more accurate analysis in its `-copylock` and `-printf` checks,
and a new `-tests` check that checks the name and signature of likely test functions.
To avoid confusion with the new `-tests` check, the old, unadvertised
`-test` option has been removed; it was equivalent to `-all` `-shadow`.

The `vet` command also has a new check,
`-lostcancel`, which detects failure to call the
cancellation function returned by the `WithCancel`,
`WithTimeout`, and `WithDeadline` functions in
Go 1.7's new `context` package (see [below](#context)).
Failure to call the function prevents the new `Context`
from being reclaimed until its parent is canceled.
(The background context is never canceled.)

### Go tool dist

The new subcommand “`go` `tool` `dist` `list`”
prints all supported operating system/architecture pairs.

### Go tool trace

The “`go` `tool` `trace`” command,
[introduced in Go 1.5](/doc/go1.5#trace_command),
has been refined in various ways.

First, collecting traces is significantly more efficient than in past releases.
In this release, the typical execution-time overhead of collecting a trace is about 25%;
in past releases it was at least 400%.
Second, trace files now include file and line number information,
making them more self-contained and making the
original executable optional when running the trace tool.
Third, the trace tool now breaks up large traces to avoid limits
in the browser-based viewer.

Although the trace file format has changed in this release,
the Go 1.7 tools can still read traces from earlier releases.

---
Source: The Go project, https://go.dev/doc/go1.7. Licence: BSD 3-Clause, text CC BY 4.0.
