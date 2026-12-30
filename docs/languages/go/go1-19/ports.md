# Introduction to Go 1.19: Ports

### LoongArch 64-bit

Go 1.19 adds support for the Loongson 64-bit architecture
[LoongArch](https://loongson.github.io/LoongArch-Documentation)
on Linux (`GOOS=linux`, `GOARCH=loong64`).
The implemented ABI is LP64D. Minimum kernel version supported is 5.19.

Note that most existing commercial Linux distributions for LoongArch come
with older kernels, with a historical incompatible system call ABI.
Compiled binaries will not work on these systems, even if statically linked.
Users on such unsupported systems are limited to the distribution-provided
Go package.

### RISC-V

The `riscv64` port now supports passing function arguments
and result using registers. Benchmarking shows typical performance
improvements of 10% or more on `riscv64`.

---
Source: The Go project, https://go.dev/doc/go1.19. Licence: BSD 3-Clause, text CC BY 4.0.
