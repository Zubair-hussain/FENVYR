# Introduction to Go 1.27: Ports

### Darwin

As [announced](go1.26#darwin) in the Go 1.26 release notes,
Go 1.27 requires macOS 13 Ventura or later;
support for previous versions has been discontinued.

### PowerPC

On the big-endian 64-bit PowerPC port on Linux (`GOOS=linux` `GOARCH=ppc64`),
the Go toolchain now generates binaries that use the ELFv2
system ABI.
ELFv2 support requires Linux kernel 3.13 or later.
RHEL7 backported this support to its 3.10 kernel.

Cgo, position-independent executables (PIE), and external linking
are now supported.
Using these features requires an ELFv2 compatible runtime
(libc and all linked and loaded libraries).

For programs that do not use cgo, the Go toolchain still
generates static binaries with internal linking by default.
For programs that have cgo options, if a static, pure-Go binary
is needed, one can set the environment variable `CGO_ENABLED=0`
when running `go build`.

---
Source: The Go project, https://go.dev/doc/go1.27. Licence: BSD 3-Clause, text CC BY 4.0.
