# ThinLTO: Current Status

### Clang/LLVM

The 3.9 release of clang includes ThinLTO support. However, ThinLTO
is under active development, and new features, improvements and bugfixes
are being added for the next release. For the latest ThinLTO support,
[build a recent version of clang and LLVM](https://llvm.org/docs/CMake.html).

### Linkers

ThinLTO is currently supported for the following linkers:

- **gold (via the gold-plugin)**:
  Similar to monolithic LTO, this requires using
  a [gold linker configured with plugins enabled](https://llvm.org/docs/GoldPlugin.html).
- **ld64**:
  Starting with [Xcode 8](https://developer.apple.com/xcode/).
- **lld**:
  Starting with r284050 for ELF, r298942 for COFF.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThinLTO.html. Licence: Apache-2.0 with LLVM exceptions.
