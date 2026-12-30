# Introduction to Go 1.8: Ports

Go now supports 32-bit MIPS on Linux for both big-endian
(`linux/mips`) and little-endian machines
(`linux/mipsle`) that implement the MIPS32r1 instruction set with FPU
or kernel FPU emulation. Note that many common MIPS-based routers lack an FPU and
have firmware that doesn't enable kernel FPU emulation; Go won't run on such machines.

On DragonFly BSD, Go now requires DragonFly 4.4.4 or later.

On OpenBSD, Go now requires OpenBSD 5.9 or later.

The Plan 9 port's networking support is now much more complete
and matches the behavior of Unix and Windows with respect to deadlines
and cancellation. For Plan 9 kernel requirements, see the
[Plan 9 wiki page](/wiki/Plan9).

Go 1.8 now only supports OS X 10.8 or later. This is likely the last
Go release to support 10.8. Compiling Go or running
binaries on older OS X versions is untested.

Go 1.8 will be the last release to support Linux on ARMv5E and ARMv6 processors:
Go 1.9 will likely require the ARMv6K (as found in the Raspberry Pi 1) or later.
To identify whether a Linux system is ARMv6K or later, run
“`go` `tool` `dist` `-check-armv6k`”
(to facilitate testing, it is also possible to just copy the `dist` command to the
system without installing a full copy of Go 1.8)
and if the program terminates with output "ARMv6K supported." then the system
implements ARMv6K or later.
Go on non-Linux ARM systems already requires ARMv6K or later.

`zos` is now a recognized value for `GOOS`,
reserved for the z/OS operating system.

### Known Issues

There are some instabilities on FreeBSD and NetBSD that are known but not understood.
These can lead to program crashes in rare cases.
See
[issue 15658](/issue/15658) and
[issue 16511](/issue/16511).
Any help in solving these issues would be appreciated.

---
Source: The Go project, https://go.dev/doc/go1.8. Licence: BSD 3-Clause, text CC BY 4.0.
