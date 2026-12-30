# Introduction to Go 1.21: Ports

### Darwin

As [announced](go1.20#darwin) in the Go 1.20 release notes,
Go 1.21 requires macOS 10.15 Catalina or later;
support for previous versions has been discontinued.

### Windows

As [announced](go1.20#windows) in the Go 1.20 release notes,
Go 1.21 requires at least Windows 10 or Windows Server 2016;
support for previous versions has been discontinued.

### ARM

When building the Go distribution with `GOARCH=arm` when not running
on an ARM system (that is, when building a cross-compiler to ARM), the
default value for the `GOARM` environment variable is now always set
to `7`.
Previously the default depended on characteristics of the build
system.

When not building a cross-compiler, the default value is determined
by examining the build system.
That was true before and remains true in Go 1.21.
What has changed is the behavior when building a cross-compiler.

### WebAssembly

The new `go:wasmimport` directive can now be used in Go programs
to import functions from the WebAssembly host.

The Go scheduler now interacts much more efficiently with the
JavaScript event loop, especially in applications that block
frequently on asynchronous events.

### WebAssembly System Interface

Go 1.21 adds an experimental port to the [
WebAssembly System Interface (WASI)](https://wasi.dev/), Preview 1
(`GOOS=wasip1`, `GOARCH=wasm`).

As a result of the addition of the new `GOOS` value
"`wasip1`", Go files named `*_wasip1.go`
will now be [ignored
by Go tools](/pkg/go/build/#hdr-Build_Constraints) except when that `GOOS` value is being
used.
If you have existing filenames matching that pattern, you will
need to rename them.

### ppc64/ppc64le

On Linux, `GOPPC64=power10` now generates PC-relative instructions, prefixed
instructions, and other new Power10 instructions. On AIX, `GOPPC64=power10`
generates Power10 instructions, but does not generate PC-relative instructions.

When building position-independent binaries for `GOPPC64=power10`
`GOOS=linux` `GOARCH=ppc64le`, users can expect reduced binary
sizes in most cases, in some cases 3.5%. Position-independent binaries are built for
ppc64le with the following `-buildmode` values:
`c-archive`, `c-shared`, `shared`, `pie`, `plugin`.

### loong64

The `linux/loong64` port now supports `-buildmode=c-archive`,
`-buildmode=c-shared` and `-buildmode=pie`.

---
Source: The Go project, https://go.dev/doc/go1.21. Licence: BSD 3-Clause, text CC BY 4.0.
