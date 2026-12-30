# HIP Support: Implementation - Front-End

When `LangOpts.HIPStdPar` is set, we relax some of the HIP language specific
`Sema` checks to account for the fact that we want to consume pure unannotated
C++ code:

1. `__device__` / `__host__ __device__` functions (which would originate in
   the accelerator specific algorithm library) are allowed to call implicitly
   `__host__` functions;
2. `__global__` functions (which would originate in the accelerator specific
   algorithm library) are allowed to call implicitly `__host__` functions;
3. resolving `__builtin` availability is deferred, because it is possible that
   a `__builtin` that is unavailable on the target accelerator is not
   reachable from any offloaded algorithm, and thus will be safely removed in
   the middle-end;
4. ASM parsing / checking is deferred, because it is possible that an ASM block
   that e.g. uses some constraints that are incompatible with the target
   accelerator is not reachable from any offloaded algorithm, and thus will be
   safely removed in the middle-end.

`CodeGen` is similarly relaxed, with implicitly `__host__` functions being
emitted as well. Because CUDA device code generation otherwise discards the
exception-handling representation of a C++ `try` statement, HIPStdPar emits an
unsupported-operation marker that is diagnosed later only if the containing
function is reachable from an accelerator kernel.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
