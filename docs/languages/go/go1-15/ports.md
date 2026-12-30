# Introduction to Go 1.15: Ports

### Darwin

As [announced](go1.14#darwin) in the Go 1.14 release
notes, Go 1.15 requires macOS 10.12 Sierra or later; support for
previous versions has been discontinued.

As [announced](/doc/go1.14#darwin) in the Go 1.14 release
notes, Go 1.15 drops support for 32-bit binaries on macOS, iOS,
iPadOS, watchOS, and tvOS (the `darwin/386`
and `darwin/arm` ports). Go continues to support the
64-bit `darwin/amd64` and `darwin/arm64` ports.

### Windows

Go now generates Windows ASLR executables when `-buildmode=pie`
cmd/link flag is provided. Go command uses `-buildmode=pie`
by default on Windows.

The `-race` and `-msan` flags now always
enable `-d=checkptr`, which checks uses
of `unsafe.Pointer`. This was previously the case on all
OSes except Windows.

Go-built DLLs no longer cause the process to exit when it receives a
signal (such as Ctrl-C at a terminal).

### Android

When linking binaries for Android, Go 1.15 explicitly selects
the `lld` linker available in recent versions of the NDK.
The `lld` linker avoids crashes on some devices, and is
planned to become the default NDK linker in a future NDK version.

### OpenBSD

Go 1.15 adds support for OpenBSD 6.7 on `GOARCH=arm`
and `GOARCH=arm64`. Previous versions of Go already
supported OpenBSD 6.7 on `GOARCH=386`
and `GOARCH=amd64`.

### RISC-V

There has been progress in improving the stability and performance
of the 64-bit RISC-V port on Linux (`GOOS=linux`,
`GOARCH=riscv64`). It also now supports asynchronous
preemption.

### 386

Go 1.15 is the last release to support x87-only floating-point
hardware (`GO386=387`). Future releases will require at
least SSE2 support on 386, raising Go's
minimum `GOARCH=386` requirement to the Intel Pentium 4
(released in 2000) or AMD Opteron/Athlon 64 (released in 2003).

---
Source: The Go project, https://go.dev/doc/go1.15. Licence: BSD 3-Clause, text CC BY 4.0.
