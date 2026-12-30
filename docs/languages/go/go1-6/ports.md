# Introduction to Go 1.6: Ports

Go 1.6 adds experimental ports to
Linux on 64-bit MIPS (`linux/mips64` and `linux/mips64le`).
These ports support `cgo` but only with internal linking.

Go 1.6 also adds an experimental port to Android on 32-bit x86 (`android/386`).

On FreeBSD, Go 1.6 defaults to using `clang`, not `gcc`, as the external C compiler.

On Linux on little-endian 64-bit PowerPC (`linux/ppc64le`),
Go 1.6 now supports `cgo` with external linking and
is roughly feature complete.

On NaCl, Go 1.5 required SDK version pepper-41.
Go 1.6 adds support for later SDK versions.

On 32-bit x86 systems using the `-dynlink` or `-shared` compilation modes,
the register CX is now overwritten by certain memory references and should
be avoided in hand-written assembly.
See the [assembly documentation](/doc/asm#x86) for details.

---
Source: The Go project, https://go.dev/doc/go1.6. Licence: BSD 3-Clause, text CC BY 4.0.
