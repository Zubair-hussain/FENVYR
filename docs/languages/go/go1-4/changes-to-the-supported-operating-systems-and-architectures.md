# Introduction to Go 1.4: Changes to the supported operating systems and architectures

### Android

Go 1.4 can build binaries for ARM processors running the Android operating system.
It can also build a `.so` library that can be loaded by an Android application
using the supporting packages in the [mobile](https://golang.org/x/mobile) subrepository.
A brief description of the plans for this experimental port are available
[here](/s/go14android).

### NaCl on ARM

The previous release introduced Native Client (NaCl) support for the 32-bit x86
(`GOARCH=386`)
and 64-bit x86 using 32-bit pointers (GOARCH=amd64p32).
The 1.4 release adds NaCl support for ARM (GOARCH=arm).

### Plan9 on AMD64

This release adds support for the Plan 9 operating system on AMD64 processors,
provided the kernel supports the `nsec` system call and uses 4K pages.

---
Source: The Go project, https://go.dev/doc/go1.4. Licence: BSD 3-Clause, text CC BY 4.0.
