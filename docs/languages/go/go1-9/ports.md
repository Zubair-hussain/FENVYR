# Introduction to Go 1.9: Ports

There are no new supported operating systems or processor
architectures in this release.

### ppc64x requires POWER8

Both `GOARCH=ppc64` and `GOARCH=ppc64le` now
require at least POWER8 support. In previous releases,
only `GOARCH=ppc64le` required POWER8 and the big
endian `ppc64` architecture supported older
hardware.

### FreeBSD

Go 1.9 is the last release that will run on FreeBSD 9.3,
which is already
[unsupported by FreeBSD](https://www.freebsd.org/security/unsupported.html).
Go 1.10 will require FreeBSD 10.3+.

### OpenBSD 6.0

Go 1.9 now enables PT\_TLS generation for cgo binaries and thus
requires OpenBSD 6.0 or newer. Go 1.9 no longer supports
OpenBSD 5.9.

### Known Issues

There are some instabilities on FreeBSD that are known but not understood.
These can lead to program crashes in rare cases.
See [issue 15658](/issue/15658).
Any help in solving this FreeBSD-specific issue would be appreciated.

Go stopped running NetBSD builders during the Go 1.9 development
cycle due to NetBSD kernel crashes, up to and including NetBSD 7.1.
As Go 1.9 is being released, NetBSD 7.1.1 is being released with a fix.
However, at this time we have no NetBSD builders passing our test suite.
Any help investigating the
[various NetBSD issues](https://github.com/golang/go/labels/OS-NetBSD)
would be appreciated.

---
Source: The Go project, https://go.dev/doc/go1.9. Licence: BSD 3-Clause, text CC BY 4.0.
