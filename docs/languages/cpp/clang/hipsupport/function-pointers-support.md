# HIP Support: Function Pointers Support

Function pointers' support varies with the usage mode in Clang with HIP. The following table provides an overview of the support status across different use-cases and modes.

| Use Case                                 | `-fno-gpu-rdc` Mode (default) | `-fgpu-rdc` Mode |
| ---------------------------------------- | ----------------------------- | ---------------- |
| Defined and used in the same TU          | Supported                     | Supported        |
| Defined in one TU and used in another TU | Not Supported                | Supported        |

In the `-fno-gpu-rdc` mode, the compiler calculates the resource usage of kernels based only on functions present within the same TU. This mode does not support the use of function pointers defined in a different TU due to the possibility of incorrect resource usage calculations, leading to undefined behavior.

On the other hand, the `-fgpu-rdc` mode allows the definition and use of function pointers across different TUs, as resource usage calculations can accommodate functions from disparate TUs.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
