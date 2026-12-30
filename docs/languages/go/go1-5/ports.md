# Introduction to Go 1.5: Ports

Due mostly to the industry's move away from the 32-bit x86 architecture,
the set of binary downloads provided is reduced in 1.5.
A distribution for the OS X operating system is provided only for the
`amd64` architecture, not `386`.
Similarly, the ports for Snow Leopard (Apple OS X 10.6) still work but are no
longer released as a download or maintained since Apple no longer maintains that version
of the operating system.
Also, the `dragonfly/386` port is no longer supported at all
because DragonflyBSD itself no longer supports the 32-bit 386 architecture.

There are however several new ports available to be built from source.
These include `darwin/arm` and `darwin/arm64`.
The new port `linux/arm64` is mostly in place, but `cgo`
is only supported using external linking.

Also available as experiments are `ppc64`
and `ppc64le` (64-bit PowerPC, big- and little-endian).
Both these ports support `cgo` but
only with internal linking.

On FreeBSD, Go 1.5 requires FreeBSD 8-STABLE+ because of its new use of the `SYSCALL` instruction.

On NaCl, Go 1.5 requires SDK version pepper-41. Later pepper versions are not
compatible due to the removal of the sRPC subsystem from the NaCl runtime.

On Darwin, the use of the system X.509 certificate interface can be disabled
with the `ios` build tag.

The Solaris port now has full support for cgo and the packages
[`net`](/pkg/net/) and
[`crypto/x509`](/pkg/crypto/x509/),
as well as a number of other fixes and improvements.

---
Source: The Go project, https://go.dev/doc/go1.5. Licence: BSD 3-Clause, text CC BY 4.0.
