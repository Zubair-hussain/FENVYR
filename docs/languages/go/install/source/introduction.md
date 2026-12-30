# Installing Go from source: Introduction

Go is an open source project, distributed under a
BSD-style license.
This document explains how to check out the sources,
build them on your own machine, and run them.

Most users don't need to do this, and will instead install
from precompiled binary packages as described in
Download and install,
a much simpler process.
If you want to help develop what goes into those precompiled
packages, though, read on.

There are two official Go compiler toolchains.
This document focuses on the `gc` Go
compiler and tools.
For information on how to work on `gccgo`, a more traditional
compiler using the GCC back end, see
Setting up and using gccgo.

The Go compilers support the following instruction sets:

  `amd64`, `386`

  The `x86` instruction set, 64- and 32-bit.

  `arm64`, `arm`

  The `ARM` instruction set, 64-bit (`AArch64`) and 32-bit.

  `loong64`

  The 64-bit LoongArch instruction set.

  `mips64`, `mips64le`, `mips`,  `mipsle`

  The `MIPS` instruction set, big- and little-endian, 64- and 32-bit.

  `ppc64`, `ppc64le`

  The 64-bit PowerPC instruction set, big- and little-endian.

  `riscv64`

  The 64-bit RISC-V instruction set.

  `s390x`

  The IBM z/Architecture.

  `wasm`

  WebAssembly.

The compilers can target the AIX, Android, DragonFly BSD, FreeBSD,
Illumos, Linux, macOS/iOS (Darwin), NetBSD, OpenBSD, Plan 9, Solaris,
and Windows operating systems (although not all operating systems
support all architectures).

A list of ports which are considered "first class" is available at the
first class ports
wiki page.

The full set of supported combinations is listed in the
discussion of environment variables below.

See the Go Wiki MinimumRequirements page for the
overall system requirements.

---
Source: The Go project, https://go.dev/doc/install/source. Licence: BSD 3-Clause, text CC BY 4.0.
