# Introduction to Go 1.13: Ports

Go 1.13 is the last release that will run on Native Client (NaCl).

For `GOARCH=wasm`, the new environment variable `GOWASM` takes a comma-separated list of experimental features that the binary gets compiled with.
The valid values are documented [here](/cmd/go/#hdr-Environment_variables).

### AIX

AIX on PPC64 (`aix/ppc64`) now supports cgo, external
linking, and the `c-archive` and `pie` build
modes.

### Android

Go programs are now compatible with Android 10.

### Darwin

As [announced](go1.12#darwin) in the Go 1.12 release notes,
Go 1.13 now requires macOS 10.11 El Capitan or later;
support for previous versions has been discontinued.

### FreeBSD

As [announced](go1.12#freebsd) in the Go 1.12 release notes,
Go 1.13 now requires FreeBSD 11.2 or later;
support for previous versions has been discontinued.
FreeBSD 12.0 or later requires a kernel with the `COMPAT_FREEBSD11`
option set (this is the default).

### Illumos

Go now supports Illumos with `GOOS=illumos`.
The `illumos` build tag implies the `solaris`
build tag.

### Windows

The Windows version specified by internally-linked Windows binaries
is now Windows 7 rather than NT 4.0. This was already the minimum
required version for Go, but can affect the behavior of system calls
that have a backwards-compatibility mode. These will now behave as
documented. Externally-linked binaries (any program using cgo) have
always specified a more recent Windows version.

---
Source: The Go project, https://go.dev/doc/go1.13. Licence: BSD 3-Clause, text CC BY 4.0.
