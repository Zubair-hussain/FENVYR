# Hardware-assisted AddressSanitizer Design Documentation: Introduction

`AddressSanitizer`
tags every 8 bytes of the application memory with a 1 byte tag (using *shadow memory*),
uses *redzones* to find buffer-overflows and
*quarantine* to find use-after-free.
The redzones, the quarantine, and, to a lesser extent, the shadow, are the
sources of AddressSanitizer's memory overhead.
See the [AddressSanitizer paper][addresssanitizer paper] for details.

AArch64 has [Address Tagging][address tagging] (or top-byte-ignore, TBI), a hardware feature that allows
software to use the 8 most significant bits of a 64-bit pointer as
a tag. HWASAN uses [Address Tagging][address tagging]
to implement a memory safety tool, similar to `AddressSanitizer`,
but with smaller memory overhead and slightly different (mostly better)
accuracy guarantees.

Intel's [Linear Address Masking][linear address masking] (LAM) also provides address tagging for
x86_64, though it is not widely available in hardware yet. For x86_64, HWASAN
has a limited implementation using page aliasing instead.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HardwareAssistedAddressSanitizerDesign.html. Licence: Apache-2.0 with LLVM exceptions.
