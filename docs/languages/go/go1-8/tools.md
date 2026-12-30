# Introduction to Go 1.8: Tools

### Assembler

For 64-bit x86 systems, the following instructions have been added:
`VBROADCASTSD`,
`BROADCASTSS`,
`MOVDDUP`,
`MOVSHDUP`,
`MOVSLDUP`,
`VMOVDDUP`,
`VMOVSHDUP`, and
`VMOVSLDUP`.

For 64-bit PPC systems, the common vector scalar instructions have been
added:
`LXS`,
`LXSDX`,
`LXSI`,
`LXSIWAX`,
`LXSIWZX`,
`LXV`,
`LXVD2X`,
`LXVDSX`,
`LXVW4X`,
`MFVSR`,
`MFVSRD`,
`MFVSRWZ`,
`MTVSR`,
`MTVSRD`,
`MTVSRWA`,
`MTVSRWZ`,
`STXS`,
`STXSDX`,
`STXSI`,
`STXSIWX`,
`STXV`,
`STXVD2X`,
`STXVW4X`,
`XSCV`,
`XSCVDPSP`,
`XSCVDPSPN`,
`XSCVDPSXDS`,
`XSCVDPSXWS`,
`XSCVDPUXDS`,
`XSCVDPUXWS`,
`XSCVSPDP`,
`XSCVSPDPN`,
`XSCVSXDDP`,
`XSCVSXDSP`,
`XSCVUXDDP`,
`XSCVUXDSP`,
`XSCVX`,
`XSCVXP`,
`XVCV`,
`XVCVDPSP`,
`XVCVDPSXDS`,
`XVCVDPSXWS`,
`XVCVDPUXDS`,
`XVCVDPUXWS`,
`XVCVSPDP`,
`XVCVSPSXDS`,
`XVCVSPSXWS`,
`XVCVSPUXDS`,
`XVCVSPUXWS`,
`XVCVSXDDP`,
`XVCVSXDSP`,
`XVCVSXWDP`,
`XVCVSXWSP`,
`XVCVUXDDP`,
`XVCVUXDSP`,
`XVCVUXWDP`,
`XVCVUXWSP`,
`XVCVX`,
`XVCVXP`,
`XXLAND`,
`XXLANDC`,
`XXLANDQ`,
`XXLEQV`,
`XXLNAND`,
`XXLNOR`,
`XXLOR`,
`XXLORC`,
`XXLORQ`,
`XXLXOR`,
`XXMRG`,
`XXMRGHW`,
`XXMRGLW`,
`XXPERM`,
`XXPERMDI`,
`XXSEL`,
`XXSI`,
`XXSLDWI`,
`XXSPLT`, and
`XXSPLTW`.

### Yacc

The `yacc` tool (previously available by running
“`go` `tool` `yacc`”) has been removed.
As of Go 1.7 it was no longer used by the Go compiler.
It has moved to the “tools” repository and is now available at
[`golang.org/x/tools/cmd/goyacc`](https://godoc.org/golang.org/x/tools/cmd/goyacc).

### Fix

The `fix` tool has a new “`context`”
fix to change imports from “`golang.org/x/net/context`”
to “[`context`](/pkg/context/)”.

### Pprof

The `pprof` tool can now profile TLS servers
and skip certificate validation by using the “`https+insecure`”
URL scheme.

The callgrind output now has instruction-level granularity.

### Trace

The `trace` tool has a new `-pprof` flag for
producing pprof-compatible blocking and latency profiles from an
execution trace.

Garbage collection events are now shown more clearly in the
execution trace viewer. Garbage collection activity is shown on its
own row and GC helper goroutines are annotated with their roles.

### Vet

Vet is stricter in some ways and looser where it
previously caused false positives.

Vet now checks for copying an array of locks,
duplicate JSON and XML struct field tags,
non-space-separated struct tags,
deferred calls to HTTP `Response.Body.Close`
before checking errors, and
indexed arguments in `Printf`.
It also improves existing checks.

### Compiler Toolchain

Go 1.7 introduced a new compiler back end for 64-bit x86 systems.
In Go 1.8, that back end has been developed further and is now used for
all architectures.

The new back end, based on
[static single assignment form](https://en.wikipedia.org/wiki/Static_single_assignment_form) (SSA),
generates more compact, more efficient code
and provides a better platform for optimizations
such as bounds check elimination.
The new back end reduces the CPU time required by
our benchmark programs by 20-30%
on 32-bit ARM systems. For 64-bit x86 systems, which already used the SSA back end in
Go 1.7, the gains are a more modest 0-10%. Other architectures will likely
see improvements closer to the 32-bit ARM numbers.

The temporary `-ssa=0` compiler flag introduced in Go 1.7
to disable the new back end has been removed in Go 1.8.

In addition to enabling the new compiler back end for all systems,
Go 1.8 also introduces a new compiler front end. The new compiler
front end should not be noticeable to users but is the foundation for
future performance work.

The compiler and linker have been optimized and run faster in this
release than in Go 1.7, although they are still slower than we would
like and will continue to be optimized in future releases.
Compared to the previous release, Go 1.8 is
[about 15% faster](https://dave.cheney.net/2016/11/19/go-1-8-toolchain-improvements).

### Cgo

The Go tool now remembers the value of the `CGO_ENABLED` environment
variable set during `make.bash` and applies it to all future compilations
by default to fix issue [#12808](/issue/12808).
When doing native compilation, it is rarely necessary to explicitly set
the `CGO_ENABLED` environment variable as `make.bash`
will detect the correct setting automatically. The main reason to explicitly
set the `CGO_ENABLED` environment variable is when your environment
supports cgo, but you explicitly do not want cgo support, in which case, set
`CGO_ENABLED=0` during `make.bash` or `all.bash`.

The environment variable `PKG_CONFIG` may now be used to
set the program to run to handle `#cgo` `pkg-config`
directives. The default is `pkg-config`, the program
always used by earlier releases. This is intended to make it easier
to cross-compile
[cgo](/cmd/cgo/) code.

The [cgo](/cmd/cgo/) tool now supports a `-srcdir`
option, which is used by the [go](/cmd/go/) command.

If [cgo](/cmd/cgo/) code calls `C.malloc`, and
`malloc` returns `NULL`, the program will now
crash with an out of memory error.
`C.malloc` will never return `nil`.
Unlike most C functions, `C.malloc` may not be used in a
two-result form returning an errno value.

If [cgo](/cmd/cgo/) is used to call a C function passing a
pointer to a C union, and if the C union can contain any pointer
values, and if [cgo pointer
checking](/cmd/cgo/#hdr-Passing_pointers) is enabled (as it is by default), the union value is now
checked for Go pointers.

### Gccgo

Due to the alignment of Go's semiannual release schedule with GCC's
annual release schedule,
GCC release 6 contains the Go 1.6.1 version of gccgo.
We expect that the next release, GCC 7, will contain the Go 1.8
version of gccgo.

### Default GOPATH

The
[`GOPATH`
environment variable](/cmd/go/#hdr-GOPATH_environment_variable) now has a default value if it
is unset. It defaults to
`$HOME/go` on Unix and
`%USERPROFILE%/go` on Windows.

### Go get

The “`go` `get`” command now always respects
HTTP proxy environment variables, regardless of whether
the `-insecure` flag is used. In previous releases, the
`-insecure` flag had the side effect of not using proxies.

### Go bug

The new
“[`go` `bug`](/cmd/go/#hdr-Print_information_for_bug_reports)”
command starts a bug report on GitHub, prefilled
with information about the current system.

### Go doc

The
“[`go` `doc`](/cmd/go/#hdr-Show_documentation_for_package_or_symbol)”
command now groups constants and variables with their type,
following the behavior of
[`godoc`](/cmd/godoc/).

In order to improve the readability of `doc`'s
output, each summary of the first-level items is guaranteed to
occupy a single line.

Documentation for a specific method in an interface definition can
now be requested, as in
“`go` `doc` `net.Conn.SetDeadline`”.

### Plugins

Go now provides early support for plugins with a “`plugin`”
build mode for generating plugins written in Go, and a
new [`plugin`](/pkg/plugin/) package for
loading such plugins at run time. Plugin support is currently only
available on Linux. Please report any issues.

---
Source: The Go project, https://go.dev/doc/go1.8. Licence: BSD 3-Clause, text CC BY 4.0.
