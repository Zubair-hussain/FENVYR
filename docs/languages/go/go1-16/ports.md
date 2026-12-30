# Introduction to Go 1.16: Ports

### Darwin and iOS

Go 1.16 adds support of 64-bit ARM architecture on macOS (also known as
Apple Silicon) with `GOOS=darwin`, `GOARCH=arm64`.
Like the `darwin/amd64` port, the `darwin/arm64`
port supports cgo, internal and external linking, `c-archive`,
`c-shared`, and `pie` build modes, and the race
detector.

The iOS port, which was previously `darwin/arm64`, has
been renamed to `ios/arm64`. `GOOS=ios`
implies the
`darwin` build tag, just as `GOOS=android`
implies the `linux` build tag. This change should be
transparent to anyone using gomobile to build iOS apps.

The introduction of `GOOS=ios` means that file names
like `x_ios.go` will now only be built for
`GOOS=ios`; see
[`go`
`help` `buildconstraint`](/cmd/go/#hdr-Build_constraints) for details.
Existing packages that use file names of this form will have to
rename the files.

Go 1.16 adds an `ios/amd64` port, which targets the iOS
simulator running on AMD64-based macOS. Previously this was
unofficially supported through `darwin/amd64` with
the `ios` build tag set. See also
[`misc/ios/README`](/misc/ios/README) for
details about how to build programs for iOS and iOS simulator.

Go 1.16 is the last release that will run on macOS 10.12 Sierra.
Go 1.17 will require macOS 10.13 High Sierra or later.

### NetBSD

Go now supports the 64-bit ARM architecture on NetBSD (the
`netbsd/arm64` port).

### OpenBSD

Go now supports the MIPS64 architecture on OpenBSD
(the `openbsd/mips64` port). This port does not yet
support cgo.

On the 64-bit x86 and 64-bit ARM architectures on OpenBSD (the
`openbsd/amd64` and `openbsd/arm64` ports), system
calls are now made through `libc`, instead of directly using
the `SYSCALL`/`SVC` instruction. This ensures
forward-compatibility with future versions of OpenBSD. In particular,
OpenBSD 6.9 onwards will require system calls to be made through
`libc` for non-static Go binaries.

### 386

As [announced](go1.15#386) in the Go 1.15 release notes,
Go 1.16 drops support for x87 mode compilation (`GO386=387`).
Support for non-SSE2 processors is now available using soft float
mode (`GO386=softfloat`).
Users running on non-SSE2 processors should replace `GO386=387`
with `GO386=softfloat`.

### RISC-V

The `linux/riscv64` port now supports cgo and
`-buildmode=pie`. This release also includes performance
optimizations and code generation improvements for RISC-V.

---
Source: The Go project, https://go.dev/doc/go1.16. Licence: BSD 3-Clause, text CC BY 4.0.
