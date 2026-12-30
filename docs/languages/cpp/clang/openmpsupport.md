# OpenMP Support

Clang fully supports OpenMP 4.5, almost all of 5.0 and most of 5.1/2.
Clang supports offloading to X86_64, AArch64, PPC64[LE], NVIDIA GPUs (all models) and AMD GPUs (all models).

In addition, the LLVM OpenMP runtime `libomp` supports the OpenMP Tools
Interface (OMPT) on x86, x86_64, AArch64, and PPC64 on Linux, Windows, and macOS.
OMPT is also supported for NVIDIA and AMD GPUs.

For the list of supported features by OpenMP version, see:

- `OpenMP 5.0 implementation details`
- `OpenMP 5.1 implementation details`
- `OpenMP 5.2 implementation details`
- `OpenMP 6.0 implementation details`
- `OpenMP 6.1 implementation details`

This page tracks OpenMP support in Clang (C/C++) and in the LLVM OpenMP
runtimes (libomp, libomptarget, the device runtime, OMPT, and OMPD). Runtime
features apply to both C/C++ and Fortran. Fortran support in Flang is tracked on
the [Flang OpenMP Support](https://flang.llvm.org/docs/OpenMPSupport.html) page.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OpenMPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
