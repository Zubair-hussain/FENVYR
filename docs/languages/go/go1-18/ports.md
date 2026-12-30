# Introduction to Go 1.18: Ports

### AMD64

Go 1.18 introduces the new `GOAMD64` environment variable, which selects at compile time
a minimum target version of the AMD64 architecture. Allowed values are `v1`,
`v2`, `v3`, or `v4`. Each higher level requires,
and takes advantage of, additional processor features. A detailed
description can be found
[here](/wiki/MinimumRequirements#amd64).

The `GOAMD64` environment variable defaults to `v1`.

### RISC-V

The 64-bit RISC-V architecture on Linux (the `linux/riscv64` port)
now supports the `c-archive` and `c-shared` build modes.

### Linux

Go 1.18 requires Linux kernel version 2.6.32 or later.

### Windows

The `windows/arm` and `windows/arm64` ports now support
non-cooperative preemption, bringing that capability to all four Windows
ports, which should hopefully address subtle bugs encountered when calling
into Win32 functions that block for extended periods of time.

### iOS

On iOS (the `ios/arm64` port)
and iOS simulator running on AMD64-based macOS (the `ios/amd64` port),
Go 1.18 now requires iOS 12 or later; support for previous versions has been discontinued.

### FreeBSD

Go 1.18 is the last release that is supported on FreeBSD 11.x, which has
already reached end-of-life. Go 1.19 will require FreeBSD 12.2+ or FreeBSD
13.0+.
FreeBSD 13.0+ will require a kernel with the COMPAT\_FREEBSD12 option set (this is the default).

---
Source: The Go project, https://go.dev/doc/go1.18. Licence: BSD 3-Clause, text CC BY 4.0.
