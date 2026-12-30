# Hardware-assisted AddressSanitizer Design Documentation: Supported architectures

HWASAN relies on [Address Tagging][address tagging] which is only available on AArch64.
For other 64-bit architectures it is possible to remove the address tags
before every load and store by compiler instrumentation, but this variant
will have limited deployability since not all of the code is
typically instrumented.

On x86_64, HWASAN utilizes page aliasing to place tags in userspace address
bits. Currently only heap tagging is supported. The page aliases rely on
shared memory, which will cause heap memory to be shared between processes if
the application calls `fork()`. Therefore x86_64 is really only safe for
applications that do not fork.

HWASAN does not currently support 32-bit architectures since they do not
support [Address Tagging][address tagging] and the address space is too constrained to easily
implement page aliasing.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HardwareAssistedAddressSanitizerDesign.html. Licence: Apache-2.0 with LLVM exceptions.
