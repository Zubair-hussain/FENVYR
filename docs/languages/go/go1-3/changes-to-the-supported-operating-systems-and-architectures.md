# Introduction to Go 1.3: Changes to the supported operating systems and architectures

### Removal of support for Windows 2000

Microsoft stopped supporting Windows 2000 in 2010.
Since it has [implementation difficulties](https://codereview.appspot.com/74790043)
regarding exception handling (signals in Unix terminology),
as of Go 1.3 it is not supported by Go either.

### Support for DragonFly BSD

Go 1.3 now includes experimental support for DragonFly BSD on the `amd64` (64-bit x86) and `386` (32-bit x86) architectures.
It uses DragonFly BSD 3.6 or above.

### Support for FreeBSD

It was not announced at the time, but since the release of Go 1.2, support for Go on FreeBSD
requires FreeBSD 8 or above.

As of Go 1.3, support for Go on FreeBSD requires that the kernel be compiled with the
`COMPAT_FREEBSD32` flag configured.

In concert with the switch to EABI syscalls for ARM platforms, Go 1.3 will run only on FreeBSD 10.
The x86 platforms, 386 and amd64, are unaffected.

### Support for Native Client

Support for the Native Client virtual machine architecture has returned to Go with the 1.3 release.
It runs on the 32-bit Intel architectures (`GOARCH=386`) and also on 64-bit Intel, but using
32-bit pointers (`GOARCH=amd64p32`).
There is not yet support for Native Client on ARM.
Note that this is Native Client (NaCl), not Portable Native Client (PNaCl).
Details about Native Client are [here](https://developers.google.com/native-client/dev/);
how to set up the Go version is described [here](/wiki/NativeClient).

### Support for NetBSD

As of Go 1.3, support for Go on NetBSD requires NetBSD 6.0 or above.

### Support for OpenBSD

As of Go 1.3, support for Go on OpenBSD requires OpenBSD 5.5 or above.

### Support for Plan 9

Go 1.3 now includes experimental support for Plan 9 on the `386` (32-bit x86) architecture.
It requires the `Tsemacquire` syscall, which has been in Plan 9 since June, 2012.

### Support for Solaris

Go 1.3 now includes experimental support for Solaris on the `amd64` (64-bit x86) architecture.
It requires illumos, Solaris 11 or above.

---
Source: The Go project, https://go.dev/doc/go1.3. Licence: BSD 3-Clause, text CC BY 4.0.
