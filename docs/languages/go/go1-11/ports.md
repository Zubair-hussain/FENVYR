# Introduction to Go 1.11: Ports

As [announced in the Go 1.10 release notes](go1.10#ports), Go 1.11 now requires
OpenBSD 6.2 or later, macOS 10.10 Yosemite or later, or Windows 7 or later;
support for previous versions of these operating systems has been removed.

Go 1.11 supports the upcoming OpenBSD 6.4 release. Due to changes in
the OpenBSD kernel, older versions of Go will not work on OpenBSD 6.4.

There are [known issues](/issue/25206) with NetBSD on i386 hardware.

The race detector is now supported on `linux/ppc64le`
and, to a lesser extent, on `netbsd/amd64`. The NetBSD race detector support
has [known issues](/issue/26403).

The memory sanitizer (`-msan`) is now supported on `linux/arm64`.

The build modes `c-shared` and `c-archive` are now supported on
`freebsd/amd64`.

On 64-bit MIPS systems, the new environment variable settings
`GOMIPS64=hardfloat` (the default) and
`GOMIPS64=softfloat` select whether to use
hardware instructions or software emulation for floating-point computations.
For 32-bit systems, the environment variable is still `GOMIPS`,
as [added in Go 1.10](go1.10#mips).

On soft-float ARM systems (`GOARM=5`), Go now uses a more
efficient software floating point interface. This is transparent to
Go code, but ARM assembly that uses floating-point instructions not
guarded on GOARM will break and must be ported to
the [new interface](/cl/107475).

Go 1.11 on ARMv7 no longer requires a Linux kernel configured
with `KUSER_HELPERS`. This setting is enabled in default
kernel configurations, but is sometimes disabled in stripped-down
configurations.

### WebAssembly

Go 1.11 adds an experimental port to [WebAssembly](https://webassembly.org)
(`js/wasm`).

Go programs currently compile to one WebAssembly module that
includes the Go runtime for goroutine scheduling, garbage
collection, maps, etc.
As a result, the resulting size is at minimum around
2 MB, or 500 KB compressed. Go programs can call into JavaScript
using the new experimental
[`syscall/js`](/pkg/syscall/js/) package.
Binary size and interop with other languages has not yet been a
priority but may be addressed in future releases.

As a result of the addition of the new `GOOS` value
"`js`" and `GOARCH` value "`wasm`",
Go files named `*_js.go` or `*_wasm.go` will
now be [ignored by Go
tools](/pkg/go/build/#hdr-Build_Constraints) except when those GOOS/GOARCH values are being used.
If you have existing filenames matching those patterns, you will need to rename them.

More information can be found on the
[WebAssembly wiki page](/wiki/WebAssembly).

### RISC-V GOARCH values reserved

The main Go compiler does not yet support the RISC-V architecture
but we've reserved the `GOARCH` values
"`riscv`" and "`riscv64`", as used by Gccgo,
which does support RISC-V. This means that Go files
named `*_riscv.go` will now also
be [ignored by Go
tools](/pkg/go/build/#hdr-Build_Constraints) except when those GOOS/GOARCH values are being used.

---
Source: The Go project, https://go.dev/doc/go1.11. Licence: BSD 3-Clause, text CC BY 4.0.
