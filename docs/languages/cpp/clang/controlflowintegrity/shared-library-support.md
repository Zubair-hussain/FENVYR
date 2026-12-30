# Control Flow Integrity: Shared library support

Use **-f[no-]sanitize-cfi-cross-dso** to enable the cross-DSO control
flow integrity mode, which allows all CFI schemes listed above to
apply across DSO boundaries. As in the regular CFI, each DSO must be
built with `-flto` or `-flto=thin`.

Normally, CFI checks will only be performed for classes that have hidden LTO
visibility. With this flag enabled, the compiler will emit cross-DSO CFI
checks for all classes, except for those which appear in the CFI ignorelist
or which use a `no_sanitize` attribute.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ControlFlowIntegrity.html. Licence: Apache-2.0 with LLVM exceptions.
