# Clang Compiler User's Manual: OpenMP Features

Clang supports all OpenMP 4.5 directives and clauses. See `OpenMPSupport`
for additional details.

Use `-fopenmp` to enable OpenMP. Support for OpenMP can be disabled with
`-fno-openmp`.

Use `-fopenmp-simd` to enable OpenMP simd features only, without linking
the runtime library; for combined constructs
(e.g. `#pragma omp parallel for simd`) the non-simd directives and clauses
will be ignored. This can be disabled with `-fno-openmp-simd`.

### Controlling implementation limits

**`-fopenmp-use-tls`**

Controls code generation for OpenMP threadprivate variables. In presence of
this option all threadprivate variables are generated the same way as thread
local variables, using TLS support. If `-fno-openmp-use-tls`
is provided or target does not support TLS, code generation for threadprivate
variables relies on OpenMP runtime library.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UsersManual.html. Licence: Apache-2.0 with LLVM exceptions.
