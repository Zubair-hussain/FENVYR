# Introduction to Go 1.9: Tools

### Parallel Compilation

The Go compiler now supports compiling a package's functions in parallel, taking
advantage of multiple cores. This is in addition to the `go` command's
existing support for parallel compilation of separate packages.
Parallel compilation is on by default, but it can be disabled by setting the
environment variable `GO19CONCURRENTCOMPILATION` to `0`.

### Vendor matching with ./...

By popular request, `./...` no longer matches packages
in `vendor` directories in tools accepting package names,
such as `go` `test`. To match vendor
directories, write `./vendor/...`.

### Moved GOROOT

The [go tool](/cmd/go/) will now use the path from which it
was invoked to attempt to locate the root of the Go install tree.
This means that if the entire Go installation is moved to a new
location, the go tool should continue to work as usual.
This may be overridden by setting `GOROOT` in the environment,
which should only be done in unusual circumstances.
Note that this does not affect the result of
the [runtime.GOROOT](/pkg/runtime/#GOROOT) function, which
will continue to report the original installation location;
this may be fixed in later releases.

### Compiler Toolchain

Complex division is now C99-compatible. This has always been the
case in gccgo and is now fixed in the gc toolchain.

The linker will now generate DWARF information for cgo executables on Windows.

The compiler now includes lexical scopes in the generated DWARF if the
`-N -l` flags are provided, allowing
debuggers to hide variables that are not in scope. The `.debug_info`
section is now DWARF version 4.

The values of `GOARM` and `GO386` now affect a
compiled package's build ID, as used by the `go` tool's
dependency caching.

### Assembler

The four-operand ARM `MULA` instruction is now assembled correctly,
with the addend register as the third argument and the result
register as the fourth and final argument.
In previous releases, the two meanings were reversed.
The three-operand form, in which the fourth argument is implicitly
the same as the third, is unaffected.
Code using four-operand `MULA` instructions
will need to be updated, but we believe this form is very rarely used.
`MULAWT` and `MULAWB` were already
using the correct order in all forms and are unchanged.

The assembler now supports `ADDSUBPS/PD`, completing the
two missing x86 SSE3 instructions.

### Doc

Long lists of arguments are now truncated. This improves the readability
of `go` `doc` on some generated code.

Viewing documentation on struct fields is now supported.
For example, `go` `doc` `http.Client.Jar`.

### Env

The new `go` `env` `-json` flag
enables JSON output, instead of the default OS-specific output
format.

### Test

The [`go` `test`](/cmd/go/#hdr-Description_of_testing_flags)
command accepts a new `-list` flag, which takes a regular
expression as an argument and prints to stdout the name of any
tests, benchmarks, or examples that match it, without running them.

### Pprof

Profiles produced by the `runtime/pprof` package now
include symbol information, so they can be viewed
in `go` `tool` `pprof`
without the binary that produced the profile.

The `go` `tool` `pprof` command now
uses the HTTP proxy information defined in the environment, using
[`http.ProxyFromEnvironment`](/pkg/net/http/#ProxyFromEnvironment).

### Vet

The [`vet` command](/cmd/vet/)
has been better integrated into the
[`go` tool](/cmd/go/),
so `go` `vet` now supports all standard build
flags while `vet`'s own flags are now available
from `go` `vet` as well as
from `go` `tool` `vet`.

### Gccgo

Due to the alignment of Go's semiannual release schedule with GCC's
annual release schedule,
GCC release 7 contains the Go 1.8.3 version of gccgo.
We expect that the next release, GCC 8, will contain the Go 1.10
version of gccgo.

---
Source: The Go project, https://go.dev/doc/go1.9. Licence: BSD 3-Clause, text CC BY 4.0.
