# Clang Linker Wrapper: Matching

The linker wrapper will link extracted device code that is compatible with each
other. Generally, this requires that the target triple, the architecture and
the optional `code` list match.
An exception is made when the architecture is listed as `generic`, which will
cause it to be linked with any other device code with the same target triple.
The exception only goes one way: device code with a `code` list is not linked
into `generic` device code.

The `code` list is only needed when the architecture is a virtual one that
several devices share, and it names the real devices to compile the device code
for ahead of time.
Currently, only SYCL device code for Intel GPUs has a `code` list: the
architecture is an IGCA target, e.g. `igca_30r`, and `code` lists its Intel
GPUs, e.g. `xe-mtl-u`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangLinkerWrapper.html. Licence: Apache-2.0 with LLVM exceptions.
