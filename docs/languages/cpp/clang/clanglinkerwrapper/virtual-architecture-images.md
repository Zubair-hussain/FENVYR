# Clang Linker Wrapper: Virtual Architecture Images

The `embed-virtual-arch` string entry in an image's offload binary metadata
records whether to embed the virtual architecture code (e.g. SPIR-V) alongside
the code compiled ahead of time: `1` to embed it, `0` to drop it. A missing
entry means the default for the image's offload kind. The driver writes the
entry only when it differs from that default. Any other value, including an
empty one, is an error.

Within a link group, generic images (`arch=generic`, e.g. from objects compiled
without `--offload-arch`) are ignored. Currently only SYCL acts on this entry:
if all other images ask to drop the virtual architecture code, the linker
wrapper passes `--no-embed-virtual-arch` to `clang-sycl-linker`. If only some of
them do, it warns and does not pass the flag.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangLinkerWrapper.html. Licence: Apache-2.0 with LLVM exceptions.
