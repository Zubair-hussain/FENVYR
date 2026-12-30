# Introduction to Go 1.17: Ports

### Darwin

As [announced](go1.16#darwin) in the Go 1.16 release
notes, Go 1.17 requires macOS 10.13 High Sierra or later; support
for previous versions has been discontinued.

### Windows

Go 1.17 adds support of 64-bit ARM architecture on Windows (the
`windows/arm64` port). This port supports cgo.

### OpenBSD

The 64-bit MIPS architecture on OpenBSD (the `openbsd/mips64`
port) now supports cgo.

In Go 1.16, on the 64-bit x86 and 64-bit ARM architectures on
OpenBSD (the `openbsd/amd64` and `openbsd/arm64`
ports) system calls are made through `libc`, instead
of directly using machine instructions. In Go 1.17, this is also
done on the 32-bit x86 and 32-bit ARM architectures on OpenBSD
(the `openbsd/386` and `openbsd/arm` ports).
This ensures compatibility with OpenBSD 6.9 onwards, which require
system calls to be made through `libc` for non-static
Go binaries.

### ARM64

Go programs now maintain stack frame pointers on the 64-bit ARM
architecture on all operating systems. Previously, stack frame
pointers were only enabled on Linux, macOS, and iOS.

### loong64 GOARCH value reserved

The main Go compiler does not yet support the LoongArch
architecture, but we've reserved the `GOARCH` value
"`loong64`".
This means that Go files named `*_loong64.go` will now
be [ignored by Go
tools](/pkg/go/build/#hdr-Build_Constraints) except when that GOARCH value is being used.

---
Source: The Go project, https://go.dev/doc/go1.17. Licence: BSD 3-Clause, text CC BY 4.0.
