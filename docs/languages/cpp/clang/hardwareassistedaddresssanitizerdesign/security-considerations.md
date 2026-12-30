# Hardware-assisted AddressSanitizer Design Documentation: Security Considerations

HWASAN is a bug detection tool and its runtime is not meant to be
linked against production executables. While it may be useful for testing,
HWASAN's runtime was not developed with security-sensitive
constraints in mind and may compromise the security of the resulting executable.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HardwareAssistedAddressSanitizerDesign.html. Licence: Apache-2.0 with LLVM exceptions.
