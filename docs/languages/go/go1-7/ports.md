# Introduction to Go 1.7: Ports

Go 1.7 adds support for macOS 10.12 Sierra.
Binaries built with versions of Go before 1.7 will not work
correctly on Sierra.

Go 1.7 adds an experimental port to [Linux on z Systems](https://en.wikipedia.org/wiki/Linux_on_z_Systems) (`linux/s390x`)
and the beginning of a port to Plan 9 on ARM (`plan9/arm`).

The experimental ports to Linux on 64-bit MIPS (`linux/mips64` and `linux/mips64le`)
added in Go 1.6 now have full support for cgo and external linking.

The experimental port to Linux on little-endian 64-bit PowerPC (`linux/ppc64le`)
now requires the POWER8 architecture or later.
Big-endian 64-bit PowerPC (`linux/ppc64`) only requires the
POWER5 architecture.

The OpenBSD port now requires OpenBSD 5.6 or later, for access to the [_getentropy_(2)](https://man.openbsd.org/getentropy.2) system call.

### Known Issues

There are some instabilities on FreeBSD that are known but not understood.
These can lead to program crashes in rare cases.
See [issue 16136](/issue/16136),
[issue 15658](/issue/15658),
and [issue 16396](/issue/16396).
Any help in solving these FreeBSD-specific issues would be appreciated.

---
Source: The Go project, https://go.dev/doc/go1.7. Licence: BSD 3-Clause, text CC BY 4.0.
