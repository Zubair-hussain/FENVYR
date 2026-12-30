# OpenCL Support: C++ for OpenCL Implementation Status

Clang implements language versions 1.0 and 2021 published in [the official
release of C++ for OpenCL Documentation](https://github.com/KhronosGroup/OpenCL-Docs/releases/tag/cxxforopencl-docrev2021.12).

Limited support of experimental C++ libraries is described in the `experimental features`.

GitHub issues for this functionality are typically prefixed
with '[C++4OpenCL]' - click [here](https://github.com/llvm/llvm-project/issues?q=is%3Aissue+is%3Aopen+%5BC%2B%2B4OpenCL%5D)
to view the full bug list.

### Missing features or with limited support

- Support of C++ for OpenCL 2021 is currently in experimental phase. Refer to
  `OpenCL 3.0 status` for details of common missing
  functionality from OpenCL 3.0.
- IR generation for non-trivial global destructors is incomplete (See:
  [PR48047](https://llvm.org/PR48047)).
- Support of [destructors with non-default address spaces](https://www.khronos.org/opencl/assets/CXX_for_OpenCL.html#_construction_initialization_and_destruction)
  is incomplete (See: [D109609](https://reviews.llvm.org/D109609)).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OpenCLSupport.html. Licence: Apache-2.0 with LLVM exceptions.
