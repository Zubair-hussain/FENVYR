# HIP Support: Open Questions / Future Developments

1. The restriction on the use of `static` / `thread` storage duration
   variables in offloaded algorithms might be lifted;
2. The restriction on the use of dynamic memory allocation in offloaded
   algorithms will be lifted in the future.
3. The restriction on the use of pointers to function, and associated features
   such as dynamic polymorphism might be lifted in the future, when running in
   **HMM Mode**;
4. Offload support might be extended to cases where the `parallel_policy` is
   used for some or all targets.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
