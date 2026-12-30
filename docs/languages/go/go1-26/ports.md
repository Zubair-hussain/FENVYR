# Introduction to Go 1.26: Ports

### Darwin

Go 1.26 is the last release that will run on macOS 12 Monterey. Go 1.27 will require macOS 13 Ventura or later.

### FreeBSD

The freebsd/riscv64 port (`GOOS=freebsd GOARCH=riscv64`) has been marked [broken](/wiki/PortingPolicy#broken-ports).
See [issue 76475](/issue/76475) for details.

### Windows

As [announced](/doc/go1.25#windows) in the Go 1.25 release notes, the
[broken](/doc/go1.24#windows) 32-bit windows/arm port (`GOOS=windows`
`GOARCH=arm`) has been removed.

### PowerPC

Go 1.26 is the last release that supports the ELFv1 ABI on the big-endian
64-bit PowerPC port on Linux (`GOOS=linux` `GOARCH=ppc64`).
It will switch to the ELFv2 ABI in Go 1.27.
As the port does not currently support linking against other ELF objects,
we expect this change to be transparent to users.

### RISC-V

The `linux/riscv64` port now supports the race detector.

### S390X

The `s390x` port now supports passing function arguments and results using registers.

### WebAssembly

The compiler now unconditionally makes use of the sign extension
and non-trapping floating-point to integer conversion instructions.
These features have been standardized since at least Wasm 2.0.
The corresponding `GOWASM` settings, `signext` and `satconv`, are now ignored.

For WebAssembly applications, the runtime now manages chunks of
heap memory in much smaller increments, leading to significantly
reduced memory usage for applications with heaps less than around
16 MiB in size.

---
Source: The Go project, https://go.dev/doc/go1.26. Licence: BSD 3-Clause, text CC BY 4.0.
